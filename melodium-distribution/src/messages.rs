use melodium_common::{descriptor::Version, executive::Log};
use melodium_share::{Collection, Identifier, RawValue, TransmissionValue};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use uuid::Uuid;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Message {
    AskDistribution(AskDistribution),
    ConfirmDistribution(ConfirmDistribution),
    LoadAndLaunch(LoadAndLaunch),
    LaunchStatus(LaunchStatus),
    Instanciate(Instanciate),
    InstanciateStatus(InstanciateStatus),
    InputData(InputData),
    CloseInput(CloseInput),
    OutputData(OutputData),
    CloseOutput(CloseOutput),
    Ended,
    Log(Log),
    LogEnded,
    Debug(melodium_share::Event),
    DebugEnded,
    Probe,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct AskDistribution {
    pub melodium_version: Version,
    pub distribution_version: Version,
    pub key: Uuid,
    pub asking_run_id: Uuid,
    pub group_id: Uuid,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ConfirmDistribution {
    pub accept: bool,
    pub melodium_version: Version,
    pub distribution_version: Version,
    pub key: Uuid,
    pub confirming_run_id: Uuid,
    pub group_id: Uuid,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct LoadAndLaunch {
    pub collection: Collection,
    pub entrypoint: Identifier,
    pub parameters: HashMap<String, RawValue>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub enum LaunchStatus {
    Ok,
    Failure(String),
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Instanciate {
    pub id: u64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum InstanciateStatus {
    Ok { id: u64 },
    Failure { id: u64, message: String },
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct InputData {
    pub id: u64,
    pub name: String,
    pub data: TransmissionValue,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CloseInput {
    pub id: u64,
    pub name: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct OutputData {
    pub id: u64,
    pub name: String,
    pub data: TransmissionValue,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CloseOutput {
    pub id: u64,
    pub name: String,
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Utc;
    use melodium_share::{Event, EventKind, RawValue};
    use std::collections::BTreeMap;

    #[test]
    fn nested_distant_debug_event_roundtrips_through_cbor() {
        let inner = Event {
            timestamp: Utc::now(),
            kind: EventKind::ModelBuilt {
                model: "std/test::Thing".parse().unwrap(),
                parameters: BTreeMap::from([
                    (
                        "text".to_string(),
                        RawValue::String("a \"quoted\"\ntext".to_string()),
                    ),
                    ("big".to_string(), RawValue::U128(u128::MAX)),
                    ("infinity".to_string(), RawValue::F64(f64::INFINITY)),
                ]),
                host_treatment: melodium_share::HostTreatment::Direct,
                host_build: None,
                label: "label".to_string(),
            },
        };
        let message = Message::Debug(Event {
            timestamp: Utc::now(),
            kind: EventKind::Distant {
                run_id: Uuid::new_v4(),
                event: Box::new(Event {
                    timestamp: Utc::now(),
                    kind: EventKind::Distant {
                        run_id: Uuid::new_v4(),
                        event: Box::new(inner),
                    },
                }),
            },
        });

        let mut data = Vec::new();
        ciborium::into_writer(&message, &mut data).unwrap();
        let decoded: Message = ciborium::de::from_reader(data.as_slice()).unwrap();
        assert_eq!(decoded, message);
    }
}
