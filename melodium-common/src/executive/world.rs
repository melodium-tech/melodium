use crate::{
    descriptor::{Collection, DataType},
    executive::{
        Context, ContinuousFuture, DistantEvent, Input, Level, Log, ModelId, Output, Outputs,
        TrackFuture, Value,
    },
};
use async_trait::async_trait;
use core::fmt::Debug;
use std::{collections::HashMap, sync::Arc};
use uuid::Uuid;

pub type TrackId = usize;
pub type TrackCreationCallback = Box<dyn FnOnce(Box<dyn Outputs>) -> Vec<TrackFuture> + Send>;
pub type DirectCreationCallback = Box<
    dyn FnOnce(
            HashMap<String, Box<dyn Output>>,
            HashMap<String, Box<dyn Input>>,
        ) -> Vec<TrackFuture>
        + Send,
>;

#[async_trait]
pub trait World: Debug + Send + Sync {
    fn collection(&self) -> Arc<Collection>;
    fn add_continuous_task(&self, task: ContinuousFuture);
    async fn create_track(
        &self,
        id: ModelId,
        source: &str,
        params: &HashMap<String, Value>,
        generics: Option<&HashMap<String, DataType>>,
        contexts: Vec<Arc<dyn Context>>,
        parent_track: Option<TrackId>,
        callback: Option<TrackCreationCallback>,
    );
    async fn log(&self, level: Level, label: String, message: String, track_id: Option<TrackId>);
    async fn inject_log(&self, log: Log) -> Result<(), ()>;
    /// Injects a debug event produced by the distant engine running as `run_id`.
    ///
    /// The texts of the event are masked before it is emitted.
    async fn inject_debug(&self, run_id: Uuid, event: Box<dyn DistantEvent>) -> Result<(), ()>;
    /// Resolves once no track is running nor pending anymore (having run at
    /// least one first), and every continuous task ended or waits the same
    /// way, independently of whether the engine will actually auto-end. Lets
    /// a continuous task that is itself waiting on some event only fired in
    /// reaction to a track running (e.g. a model waiting to be started by a
    /// treatment instance that may never run) detect that no track will ever
    /// run again, instead of waiting forever or relying on an arbitrary
    /// timeout. Only continuous tasks are expected to wait for it.
    async fn wait_no_more_tracks(&self);
}
