use crate::{command::*, environment::*};
use async_trait::async_trait;
use core::pin::Pin;
use melodium_core::common::executive::{SendResult, TransmissionError};
use melodium_core::*;
use melodium_macro::{mel_data, mel_treatment};
use std::{fmt::Debug, future::Future, sync::Arc};

/// Result of sending a process output chunk to the `spawn` treatment outputs.
///
/// An output nobody connected behaves as `/dev/null`: its `NoReceiver` error is discarded so the
/// process keeps running. Any other error (receivers closed) still stops the reading.
fn discard_unconnected(result: SendResult) -> Result<(), ()> {
    match result {
        Ok(()) | Err(TransmissionError::NoReceiver) => Ok(()),
        Err(_) => Err(()),
    }
}

pub type OnceTriggerCall<'a> =
    Box<dyn FnOnce() -> Pin<Box<dyn Future<Output = ()> + Send + 'a>> + Send + Sync + 'a>;
pub type OnceMessageCall<'a> =
    Box<dyn FnOnce(String) -> Pin<Box<dyn Future<Output = ()> + Send + 'a>> + Send + Sync + 'a>;
pub type OnceCodeCall<'a> = Box<
    dyn FnOnce(Option<i32>) -> Pin<Box<dyn Future<Output = ()> + Send + 'a>> + Send + Sync + 'a,
>;
pub type OnceRecvCall<'a> =
    Box<dyn FnOnce() -> Pin<Box<dyn Future<Output = bool> + Send + 'a>> + Send + Sync + 'a>;
pub type InDataCall<'a> = Box<
    dyn Fn() -> Pin<Box<dyn Future<Output = Result<Vec<u8>, ()>> + Send + 'a>> + Send + Sync + 'a,
>;
pub type OutDataCall<'a> = Box<
    dyn Fn(VecDeque<u8>) -> Pin<Box<dyn Future<Output = Result<(), ()>> + Send + 'a>>
        + Send
        + Sync
        + 'a,
>;

#[async_trait]
pub trait ExecutorEngine: Debug + Send + Sync {
    async fn exec(
        &self,
        command: &Command,
        environment: Option<&Environment>,
        secrets: &RevealedSecrets,
        terminate: OnceRecvCall<'async_trait>,
        started: OnceTriggerCall<'async_trait>,
        finished: OnceTriggerCall<'async_trait>,
        completed: OnceTriggerCall<'async_trait>,
        failed: OnceTriggerCall<'async_trait>,
        error: OnceMessageCall<'async_trait>,
        exit: OnceCodeCall<'async_trait>,
    );
    async fn spawn(
        &self,
        command: &Command,
        environment: Option<&Environment>,
        secrets: &RevealedSecrets,
        terminate: OnceRecvCall<'async_trait>,
        started: OnceTriggerCall<'async_trait>,
        finished: OnceTriggerCall<'async_trait>,
        completed: OnceTriggerCall<'async_trait>,
        failed: OnceTriggerCall<'async_trait>,
        error: OnceMessageCall<'async_trait>,
        exit: OnceCodeCall<'async_trait>,
        stdin: InDataCall<'async_trait>,
        stdinclose: OnceTriggerCall<'async_trait>,
        stdout: OutDataCall<'async_trait>,
        stdoutclose: OnceTriggerCall<'async_trait>,
        stderr: OutDataCall<'async_trait>,
        stderrclose: OnceTriggerCall<'async_trait>,
    );
    async fn spawn_out(
        &self,
        command: &Command,
        environment: Option<&Environment>,
        secrets: &RevealedSecrets,
        terminate: OnceRecvCall<'async_trait>,
        started: OnceTriggerCall<'async_trait>,
        finished: OnceTriggerCall<'async_trait>,
        completed: OnceTriggerCall<'async_trait>,
        failed: OnceTriggerCall<'async_trait>,
        error: OnceMessageCall<'async_trait>,
        exit: OnceCodeCall<'async_trait>,
        stdout: OutDataCall<'async_trait>,
        stdoutclose: OnceTriggerCall<'async_trait>,
        stderr: OutDataCall<'async_trait>,
        stderrclose: OnceTriggerCall<'async_trait>,
    );
}

#[derive(Debug, Serialize)]
/// Provides execution engine for external commands.
///
/// `Executor` is provided by functions, such as `|local_executor`,
/// and is aimed to be used with the `exec` and `spawn` treatments.
///
/// Commands run without shell. On Windows they are started through `CreateProcess`, which looks
/// for a command named without extension as `<name>.exe` only, ignoring `PATHEXT`: a `.bat` or
/// `.cmd` script, such as `npm`, runs with `cmd /c` (`|command("cmd", ["/c", "npm", "ci"])`),
/// and a PowerShell script with `powershell -File` (or `pwsh -File` where PowerShell 7 is
/// installed).
#[mel_data]
pub struct Executor {
    #[serde(skip)]
    pub executor: Arc<dyn ExecutorEngine>,
}

/// Executes a command.
///
/// Takes an `Executor` on which `command` will be run with the optional `environment`.
///
/// When the execution finishes, `finished` is emitted, regardless of the execution or command status.
/// `completed` is emitted if the command execution went right from executor perspective
/// (the command itself may have failed in its own logic),
/// and `exit` contains the return code of the command. `failed` is emitted if the executor
/// is not able to launch the command, and `error` contains the associated error message.
/// If `terminate` signal is received, the executor stops as soon as possible the process,
/// and `terminated` is then emitted. In that case `finished` is also emitted but not `failed`
/// or `completed`.
#[mel_treatment(
    input executor Block<Executor>
    input command Block<Command>
    input environment Block<Option<Environment>>
    input terminate Block<void>
    output started Block<void>
    output finished Block<void>
    output completed Block<void>
    output failed Block<void>
    output terminated Block<void>
    output error Block<string>
    output exit Block<Option<i32>>
    secrets_access
)]
pub async fn exec_one_terminable() {
    if let (Ok(executor), Ok(command), Ok(environment)) = (
        executor.recv_one_as::<Arc<Executor>>().await,
        command.recv_one_as::<Arc<Command>>().await,
        environment.recv_one_as::<Option<Arc<Environment>>>().await,
    ) {
        let secrets = match RevealedSecrets::reveal(environment.as_deref(), &secrets_access).await {
            Ok(secrets) => secrets,
            Err(message) => {
                let _ = failed.send_one_as(()).await;
                let _ = error.send_one_as(message).await;
                let _ = finished.send_one_as(()).await;
                return;
            }
        };
        let mut send_terminated = false;
        executor
            .executor
            .exec(
                &command,
                environment.as_deref(),
                &secrets,
                Box::new(|| {
                    Box::pin(async {
                        match terminate.recv_one().await {
                            Ok(_) => {
                                send_terminated = true;
                                true
                            }
                            Err(_) => false,
                        }
                    })
                }),
                Box::new(|| {
                    Box::pin(async {
                        let _ = started.send_one_as(()).await;
                    })
                }),
                Box::new(|| {
                    Box::pin(async {
                        let _ = finished.send_one_as(()).await;
                    })
                }),
                Box::new(|| {
                    Box::pin(async {
                        let _ = completed.send_one_as(()).await;
                    })
                }),
                Box::new(|| {
                    Box::pin(async {
                        let _ = failed.send_one_as(()).await;
                    })
                }),
                Box::new(|msg: String| {
                    Box::pin(async {
                        let _ = error.send_one_as(msg).await;
                    })
                }),
                Box::new(|code: Option<i32>| {
                    Box::pin({
                        let exit = &exit;
                        async move {
                            let _ = exit.send_one_as(code).await;
                        }
                    })
                }),
            )
            .await;
        if send_terminated {
            let _ = terminated.send_one_as(()).await;
        }
    }
}

/// Executes commands.
///
/// Takes an `Executor` on which `commands` will be run with the optional `environment`.
///
/// When the execution finishes, `finished` is emitted, regardless of the execution or commands status.
/// `completed` is emitted if all the commands executions went right from executor perspective
/// (the command thelselves may have failed in their own logic),
/// and `exit` contains the return code of each command. `failed` is emitted if the executor
/// is not able to launch a command, and `error` contains the associated error message, and no new command is executed.
/// If `terminate` signal is received, the executor stops as soon as possible the process,
/// and `terminated` is then emitted. In that case `finished` is also emitted but not `failed`
/// or `completed`.
#[mel_treatment(
    input executor Block<Executor>
    input commands Stream<Command>
    input environment Block<Option<Environment>>
    input terminate Block<void>
    output started Block<void>
    output finished Block<void>
    output completed Block<void>
    output failed Block<void>
    output terminated Block<void>
    output error Block<string>
    output exit Stream<Option<i32>>
    secrets_access
)]
pub async fn exec_terminable() {
    if let (Ok(executor), Ok(environment)) = (
        executor.recv_one_as::<Arc<Executor>>().await,
        environment.recv_one_as::<Option<Arc<Environment>>>().await,
    ) {
        let secrets = match RevealedSecrets::reveal(environment.as_deref(), &secrets_access).await {
            Ok(secrets) => secrets,
            Err(message) => {
                let _ = failed.send_one_as(()).await;
                let _ = error.send_one_as(message).await;
                let _ = finished.send_one_as(()).await;
                return;
            }
        };
        let mut first = true;
        let mut success = true;
        let mut send_terminated = false;
        while let Ok(command) = commands.recv_one_as::<Arc<Command>>().await {
            executor
                .executor
                .exec(
                    &command,
                    environment.as_deref(),
                    &secrets,
                    Box::new(|| {
                        Box::pin(async {
                            match terminate.recv_one().await {
                                Ok(_) => {
                                    send_terminated = true;
                                    true
                                }
                                Err(_) => false,
                            }
                        })
                    }),
                    Box::new(|| {
                        Box::pin(async {
                            if first {
                                let _ = started.send_one_as(()).await;
                                first = false;
                            }
                        })
                    }),
                    Box::new(|| Box::pin(async {})),
                    Box::new(|| Box::pin(async {})),
                    Box::new(|| {
                        Box::pin(async {
                            success = false;
                        })
                    }),
                    Box::new(|msg: String| {
                        Box::pin(async {
                            let _ = error.send_one_as(msg).await;
                        })
                    }),
                    Box::new(|code: Option<i32>| {
                        Box::pin({
                            let exit = &exit;
                            async move {
                                let _ = exit.send_one_as(code).await;
                            }
                        })
                    }),
                )
                .await;
            if !success || send_terminated {
                break;
            }
        }
        if success && !send_terminated {
            let _ = completed.send_one_as(()).await;
        } else if !success && !send_terminated {
            let _ = failed.send_one_as(()).await;
        } else if send_terminated {
            let _ = terminated.send_one_as(()).await;
        }
        let _ = finished.send_one_as(()).await;
    }
}

/// Spawn a command and provides input and outputs to the process.
///
/// Takes an `Executor` on which `command` will be spawned with the optional `environment`.
///
/// `stdin` corresponds to standard input of the related process, `stdout` to the standard output,
/// and `stderr` to the standard error output.
/// What the process writes on an output left unconnected is discarded.
///
/// When the execution finishes, `finished` is emitted, regardless of the execution or command status.
/// `completed` is emitted if the command execution went right from executor perspective
/// (the command itself may have failed in its own logic),
/// and `exit` contains the return code of the command. `failed` is emitted if the executor
/// is not able to launch the command, and `error` contains the associated error message.
/// If `terminate` signal is received, the executor stops as soon as possible the process,
/// and `terminated` is then emitted. In that case `finished` is also emitted but not `failed`
/// or `completed`.
#[mel_treatment(
    input executor Block<Executor>
    input command Block<Command>
    input environment Block<Option<Environment>>
    input terminate Block<void>
    input stdin Stream<byte>
    output started Block<void>
    output stdout Stream<byte>
    output stderr Stream<byte>
    output finished Block<void>
    output completed Block<void>
    output failed Block<void>
    output terminated Block<void>
    output error Block<string>
    output exit Block<Option<i32>>
    secrets_access
)]
pub async fn spawn_one_terminable() {
    if let (Ok(executor), Ok(command), Ok(environment)) = (
        executor.recv_one_as::<Arc<Executor>>().await,
        command.recv_one_as::<Arc<Command>>().await,
        environment.recv_one_as::<Option<Arc<Environment>>>().await,
    ) {
        let secrets = match RevealedSecrets::reveal(environment.as_deref(), &secrets_access).await {
            Ok(secrets) => secrets,
            Err(message) => {
                let _ = failed.send_one_as(()).await;
                let _ = error.send_one_as(message).await;
                let _ = finished.send_one_as(()).await;
                return;
            }
        };
        let mut send_terminated = false;
        executor
            .executor
            .spawn(
                &command,
                environment.as_deref(),
                &secrets,
                Box::new(|| {
                    Box::pin(async {
                        match terminate.recv_one().await {
                            Ok(_) => {
                                send_terminated = true;
                                true
                            }
                            Err(_) => false,
                        }
                    })
                }),
                Box::new(|| {
                    Box::pin(async {
                        let _ = started.send_one_as(()).await;
                    })
                }),
                Box::new(|| {
                    Box::pin(async {
                        let _ = finished.send_one_as(()).await;
                    })
                }),
                Box::new(|| {
                    Box::pin(async {
                        let _ = completed.send_one_as(()).await;
                    })
                }),
                Box::new(|| {
                    Box::pin(async {
                        let _ = failed.send_one_as(()).await;
                    })
                }),
                Box::new(|msg: String| {
                    Box::pin(async {
                        let _ = error.send_one_as(msg).await;
                    })
                }),
                Box::new(|code: Option<i32>| {
                    Box::pin({
                        let exit = &exit;
                        async move {
                            let _ = exit.send_one_as(code).await;
                        }
                    })
                }),
                Box::new(|| Box::pin(async { stdin.recv_many_as::<u8>().await.map_err(|_| ()) })),
                Box::new(|| {
                    Box::pin(async {
                        stdin.close();
                    })
                }),
                Box::new(|data: VecDeque<u8>| {
                    Box::pin(async {
                        discard_unconnected(stdout.send_many(TransmissionValue::Byte(data)).await)
                    })
                }),
                Box::new(|| {
                    Box::pin(async {
                        let _ = stdout.close().await;
                    })
                }),
                Box::new(|data: VecDeque<u8>| {
                    Box::pin(async {
                        discard_unconnected(stderr.send_many(TransmissionValue::Byte(data)).await)
                    })
                }),
                Box::new(|| {
                    Box::pin(async {
                        let _ = stderr.close().await;
                    })
                }),
            )
            .await;
        if send_terminated {
            let _ = terminated.send_one_as(()).await;
        }
    }
}

/// Spawn commands and provides outputs of the process.
///
/// Takes an `Executor` on which `commands` will be spawned with the optional `environment`.
///
/// `stdout` corresponds to the standard output,
/// and `stderr` to the standard error output.
/// What the process writes on an output left unconnected is discarded.
///
/// When the execution finishes, `finished` is emitted, regardless of the execution or command status.
/// `completed` is emitted if the command execution went right from executor perspective
/// (the command itself may have failed in its own logic),
/// and `exit` contains the return code of the command. `failed` is emitted if the executor
/// is not able to launch the command, and `error` contains the associated error message.
/// If `terminate` signal is received, the executor stops as soon as possible the process,
/// and `terminated` is then emitted. In that case `finished` is also emitted but not `failed`
/// or `completed`.
#[mel_treatment(
    input executor Block<Executor>
    input commands Stream<Command>
    input environment Block<Option<Environment>>
    input terminate Block<void>
    output started Block<void>
    output stdout Stream<byte>
    output stderr Stream<byte>
    output finished Block<void>
    output completed Block<void>
    output failed Block<void>
    output terminated Block<void>
    output error Block<string>
    output exit Stream<Option<i32>>
    secrets_access
)]
pub async fn spawn_terminable() {
    if let (Ok(executor), Ok(environment)) = (
        executor.recv_one_as::<Arc<Executor>>().await,
        environment.recv_one_as::<Option<Arc<Environment>>>().await,
    ) {
        let secrets = match RevealedSecrets::reveal(environment.as_deref(), &secrets_access).await {
            Ok(secrets) => secrets,
            Err(message) => {
                let _ = failed.send_one_as(()).await;
                let _ = error.send_one_as(message).await;
                let _ = finished.send_one_as(()).await;
                return;
            }
        };
        let mut first = true;
        let mut success = true;
        let mut send_terminated = false;
        // Set once a command's own exit code is non-zero: the commands themselves ran
        // (unlike `success = false`, which is an executor-level failure - the process
        // couldn't even be spawned), but a failed command means every subsequent one in
        // the sequence is almost always meaningless to still run (e.g. `git clone`
        // failing shouldn't be followed by `git push` against a repository that was
        // never cloned) and can waste significant time - so stop here rather than
        // running the rest of the list regardless.
        let mut nonzero_exit = false;
        while let Ok(command) = commands.recv_one_as::<Arc<Command>>().await {
            executor
                .executor
                .spawn_out(
                    &command,
                    environment.as_deref(),
                    &secrets,
                    Box::new(|| {
                        Box::pin(async {
                            match terminate.recv_one().await {
                                Ok(_) => {
                                    send_terminated = true;
                                    true
                                }
                                Err(_) => false,
                            }
                        })
                    }),
                    Box::new(|| {
                        Box::pin(async {
                            if first {
                                let _ = started.send_one_as(()).await;
                                first = false;
                            }
                        })
                    }),
                    Box::new(|| Box::pin(async {})),
                    Box::new(|| Box::pin(async {})),
                    Box::new(|| {
                        Box::pin(async {
                            success = false;
                        })
                    }),
                    Box::new(|msg: String| {
                        Box::pin(async {
                            let _ = error.send_one_as(msg).await;
                        })
                    }),
                    Box::new(|code: Option<i32>| {
                        Box::pin({
                            let exit = &exit;
                            let nonzero_exit = &mut nonzero_exit;
                            async move {
                                if code != Some(0) {
                                    *nonzero_exit = true;
                                }
                                let _ = exit.send_one_as(code).await;
                            }
                        })
                    }),
                    Box::new(|data: VecDeque<u8>| {
                        Box::pin(async {
                            discard_unconnected(
                                stdout.send_many(TransmissionValue::Byte(data)).await,
                            )
                        })
                    }),
                    Box::new(|| Box::pin(async {})),
                    Box::new(|data: VecDeque<u8>| {
                        Box::pin(async {
                            discard_unconnected(
                                stderr.send_many(TransmissionValue::Byte(data)).await,
                            )
                        })
                    }),
                    Box::new(|| Box::pin(async {})),
                )
                .await;
            if !success || send_terminated || nonzero_exit {
                break;
            }
        }
        if success && !send_terminated {
            let _ = completed.send_one_as(()).await;
        } else if !success && !send_terminated {
            let _ = failed.send_one_as(()).await;
        } else if send_terminated {
            let _ = terminated.send_one_as(()).await;
        }
        let _ = finished.send_one_as(()).await;
    }
}
