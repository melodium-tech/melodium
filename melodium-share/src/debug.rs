use super::Identifier;
use crate::RawValue;
use chrono::{DateTime, Utc};
use melodium_common::executive::DistantEvent;
use melodium_engine::{
    build::{
        ContextualEnvironment as EngineContextualEnvironment, HostTreatment as EngineHostTreatment,
    },
    debug::{
        DataContent as EngineDataContent, Event as EngineEvent, EventKind as EngineEventKind,
        InfoTrack as EngineInfoTrack, TrackCreation as EngineTrackCreation,
        TrackResult as EngineTrackResult, TransmissionDetails as EngineTransmissionDetails,
    },
};
use serde::{Deserialize, Serialize};
use std::{any::Any, borrow::Cow, collections::BTreeMap};
use uuid::Uuid;
use zeroize::Zeroize;

/// Gives the masked form of a text.
pub(crate) type TextMask<'a> = &'a dyn Fn(&str) -> Cow<'_, str>;

/// Replaces `text` by its masked form, overwriting the original when it changed.
pub(crate) fn mask_text(text: &mut String, mask: TextMask<'_>) {
    let masked = match mask(text) {
        Cow::Owned(masked) => Some(masked),
        Cow::Borrowed(_) => None,
    };
    if let Some(masked) = masked {
        std::mem::replace(text, masked).zeroize();
    }
}

fn mask_option_text(text: &mut Option<String>, mask: TextMask<'_>) {
    if let Some(text) = text {
        mask_text(text, mask);
    }
}

fn mask_values(values: &mut BTreeMap<String, RawValue>, mask: TextMask<'_>) {
    values.values_mut().for_each(|value| value.mask_texts(mask));
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "webassembly", derive(tsify::Tsify))]
#[cfg_attr(feature = "webassembly", tsify(into_wasm_abi, from_wasm_abi))]
pub struct Event {
    pub timestamp: DateTime<Utc>,
    pub kind: EventKind,
}

impl Event {
    /// Replaces every free text of the event by its masked form.
    ///
    /// Identifiers, uuids, timestamps, names and numbers are not texts to mask.
    pub(crate) fn mask_texts(&mut self, mask: TextMask<'_>) {
        let Event { timestamp: _, kind } = self;
        kind.mask_texts(mask);
    }
}

impl DistantEvent for Event {
    fn mask_texts(&mut self, mask: &dyn Fn(&str) -> Cow<'_, str>) {
        Event::mask_texts(self, mask);
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}

impl From<&EngineEvent> for Event {
    fn from(event: &EngineEvent) -> Self {
        Self {
            timestamp: event.timestamp,
            kind: (&event.kind).into(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[cfg_attr(feature = "webassembly", derive(tsify::Tsify))]
#[cfg_attr(feature = "webassembly", tsify(into_wasm_abi, from_wasm_abi))]
pub enum EventKind {
    ModelBuilt {
        model: Identifier,
        parameters: BTreeMap<String, RawValue>,
        host_treatment: HostTreatment,
        host_build: Option<u64>,
        label: String,
    },
    ModelAdded {
        model_id: u64,
        model: Identifier,
    },
    ContinuousModelsStarted,
    ContinuousModelsFinished,
    TreatmentBuilt {
        treatment: Identifier,
        environment: ContextualEnvironment,
        host_treatment: HostTreatment,
        host_build: Option<u64>,
        build_id: u64,
        label: String,
    },
    TrackAdded {
        info: InfoTrack,
        creation: TrackCreation,
    },
    TrackFinished {
        info: InfoTrack,
    },
    TreatmentStarted {
        treatment: Identifier,
        host_treatment: HostTreatment,
        host_build: Option<u64>,
        build_id: u64,
        track_id: u64,
        label: String,
    },
    TreatmentFinished {
        treatment: Identifier,
        host_treatment: HostTreatment,
        host_build: Option<u64>,
        build_id: u64,
        track_id: u64,
        label: String,
    },
    DataSent {
        output: TransmissionDetails,
        track_id: u64,
        data: DataContent,
    },
    DataTransmitted {
        output: TransmissionDetails,
        input: TransmissionDetails,
        track_id: u64,
        data: DataContent,
    },
    DataReceived {
        input: TransmissionDetails,
        track_id: u64,
        data: DataContent,
    },
    OutputClosed {
        output: TransmissionDetails,
        track_id: u64,
    },
    InputClosed {
        input: TransmissionDetails,
        track_id: u64,
    },
    /// Event produced by a distant engine, with the `run_id` of that engine.
    Distant {
        run_id: Uuid,
        event: Box<Event>,
    },
    SecretRevealed {
        secret_id: u64,
        secret_name: String,
        element: Identifier,
        label: Option<String>,
        track_id: Option<u64>,
    },
    SecretTransmitted {
        secret_id: u64,
        secret_name: String,
        element: Identifier,
        label: Option<String>,
        track_id: Option<u64>,
        transmission: String,
    },
    SecretDenied {
        secret_id: u64,
        secret_name: String,
        element: Identifier,
        label: Option<String>,
        track_id: Option<u64>,
        reason: String,
    },
    SecretResolveFailed {
        secret_id: u64,
        secret_name: String,
        element: Identifier,
        label: Option<String>,
        track_id: Option<u64>,
        error: String,
    },
}

impl EventKind {
    fn mask_texts(&mut self, mask: TextMask<'_>) {
        match self {
            EventKind::ModelBuilt {
                model: _,
                parameters,
                host_treatment: _,
                host_build: _,
                label,
            } => {
                mask_values(parameters, mask);
                mask_text(label, mask);
            }
            EventKind::ModelAdded {
                model_id: _,
                model: _,
            } => {}
            EventKind::ContinuousModelsStarted | EventKind::ContinuousModelsFinished => {}
            EventKind::TreatmentBuilt {
                treatment: _,
                environment,
                host_treatment: _,
                host_build: _,
                build_id: _,
                label,
            } => {
                environment.mask_texts(mask);
                mask_text(label, mask);
            }
            EventKind::TrackAdded { info: _, creation } => creation.mask_texts(mask),
            EventKind::TrackFinished { info: _ } => {}
            EventKind::TreatmentStarted {
                treatment: _,
                host_treatment: _,
                host_build: _,
                build_id: _,
                track_id: _,
                label,
            }
            | EventKind::TreatmentFinished {
                treatment: _,
                host_treatment: _,
                host_build: _,
                build_id: _,
                track_id: _,
                label,
            } => mask_text(label, mask),
            EventKind::DataSent {
                output,
                track_id: _,
                data,
            } => {
                output.mask_texts(mask);
                data.mask_texts(mask);
            }
            EventKind::DataTransmitted {
                output,
                input,
                track_id: _,
                data,
            } => {
                output.mask_texts(mask);
                input.mask_texts(mask);
                data.mask_texts(mask);
            }
            EventKind::DataReceived {
                input,
                track_id: _,
                data,
            } => {
                input.mask_texts(mask);
                data.mask_texts(mask);
            }
            EventKind::OutputClosed {
                output,
                track_id: _,
            } => output.mask_texts(mask),
            EventKind::InputClosed { input, track_id: _ } => input.mask_texts(mask),
            EventKind::Distant { run_id: _, event } => event.mask_texts(mask),
            EventKind::SecretRevealed {
                secret_id: _,
                secret_name: _,
                element: _,
                label,
                track_id: _,
            } => mask_option_text(label, mask),
            EventKind::SecretTransmitted {
                secret_id: _,
                secret_name: _,
                element: _,
                label,
                track_id: _,
                transmission,
            } => {
                mask_option_text(label, mask);
                mask_text(transmission, mask);
            }
            EventKind::SecretDenied {
                secret_id: _,
                secret_name: _,
                element: _,
                label,
                track_id: _,
                reason,
            } => {
                mask_option_text(label, mask);
                mask_text(reason, mask);
            }
            EventKind::SecretResolveFailed {
                secret_id: _,
                secret_name: _,
                element: _,
                label,
                track_id: _,
                error,
            } => {
                mask_option_text(label, mask);
                mask_text(error, mask);
            }
        }
    }
}

impl From<&EngineEventKind> for EventKind {
    fn from(event_kind: &EngineEventKind) -> Self {
        match event_kind {
            EngineEventKind::ModelBuilt {
                model,
                parameters,
                host_treatment,
                host_build,
                label,
            } => EventKind::ModelBuilt {
                model: model.identifier().into(),
                parameters: parameters
                    .iter()
                    .map(|(name, value)| (name.clone(), value.into()))
                    .collect(),
                host_treatment: host_treatment.into(),
                host_build: host_build.map(|id| id as u64),
                label: label.clone(),
            },
            EngineEventKind::ModelAdded { model_id, model } => EventKind::ModelAdded {
                model_id: *model_id as u64,
                model: model.identifier().into(),
            },
            EngineEventKind::ContinuousModelsStarted => EventKind::ContinuousModelsStarted,
            EngineEventKind::ContinuousModelsFinished => EventKind::ContinuousModelsFinished,
            EngineEventKind::TreatmentBuilt {
                treatment,
                environment,
                host_treatment,
                host_build,
                build_id,
                label,
            } => EventKind::TreatmentBuilt {
                treatment: treatment.identifier().into(),
                environment: environment.into(),
                host_treatment: host_treatment.into(),
                host_build: host_build.map(|id| id as u64),
                build_id: *build_id as u64,
                label: label.clone(),
            },
            EngineEventKind::TrackAdded { info, creation } => EventKind::TrackAdded {
                info: info.into(),
                creation: creation.into(),
            },
            EngineEventKind::TrackFinished { info } => {
                EventKind::TrackFinished { info: info.into() }
            }
            EngineEventKind::TreatmentStarted {
                treatment,
                host_treatment,
                host_build,
                build_id,
                track_id,
                label,
            } => EventKind::TreatmentStarted {
                treatment: treatment.identifier().into(),
                host_treatment: host_treatment.into(),
                host_build: host_build.map(|id| id as u64),
                build_id: *build_id as u64,
                track_id: *track_id as u64,
                label: label.clone(),
            },
            EngineEventKind::TreatmentFinished {
                treatment,
                host_treatment,
                host_build,
                build_id,
                track_id,
                label,
            } => EventKind::TreatmentFinished {
                treatment: treatment.identifier().into(),
                host_treatment: host_treatment.into(),
                host_build: host_build.map(|id| id as u64),
                build_id: *build_id as u64,
                track_id: *track_id as u64,
                label: label.clone(),
            },
            EngineEventKind::DataSent {
                output,
                track_id,
                data,
            } => EventKind::DataSent {
                output: output.into(),
                track_id: *track_id as u64,
                data: data.into(),
            },
            EngineEventKind::DataTransmitted {
                output,
                input,
                track_id,
                data,
            } => EventKind::DataTransmitted {
                output: output.into(),
                input: input.into(),
                track_id: *track_id as u64,
                data: data.into(),
            },
            EngineEventKind::DataReceived {
                input,
                track_id,
                data,
            } => EventKind::DataReceived {
                input: input.into(),
                track_id: *track_id as u64,
                data: data.into(),
            },
            EngineEventKind::OutputClosed { output, track_id } => EventKind::OutputClosed {
                output: output.into(),
                track_id: *track_id as u64,
            },
            EngineEventKind::InputClosed { input, track_id } => EventKind::InputClosed {
                input: input.into(),
                track_id: *track_id as u64,
            },
            EngineEventKind::Distant { run_id, event } => EventKind::Distant {
                run_id: *run_id,
                event: Box::new(
                    event
                        .as_any()
                        .downcast_ref::<Event>()
                        .expect("distant events are injected as `melodium_share::Event`")
                        .clone(),
                ),
            },
            EngineEventKind::SecretRevealed {
                secret_id,
                secret_name,
                element,
                label,
                track_id,
            } => EventKind::SecretRevealed {
                secret_id: *secret_id,
                secret_name: secret_name.clone(),
                element: element.into(),
                label: label.clone(),
                track_id: track_id.map(|id| id as u64),
            },
            EngineEventKind::SecretTransmitted {
                secret_id,
                secret_name,
                element,
                label,
                track_id,
                transmission,
            } => EventKind::SecretTransmitted {
                secret_id: *secret_id,
                secret_name: secret_name.clone(),
                element: element.into(),
                label: label.clone(),
                track_id: track_id.map(|id| id as u64),
                transmission: transmission.clone(),
            },
            EngineEventKind::SecretDenied {
                secret_id,
                secret_name,
                element,
                label,
                track_id,
                reason,
            } => EventKind::SecretDenied {
                secret_id: *secret_id,
                secret_name: secret_name.clone(),
                element: element.into(),
                label: label.clone(),
                track_id: track_id.map(|id| id as u64),
                reason: reason.clone(),
            },
            EngineEventKind::SecretResolveFailed {
                secret_id,
                secret_name,
                element,
                label,
                track_id,
                error,
            } => EventKind::SecretResolveFailed {
                secret_id: *secret_id,
                secret_name: secret_name.clone(),
                element: element.into(),
                label: label.clone(),
                track_id: track_id.map(|id| id as u64),
                error: error.clone(),
            },
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[cfg_attr(feature = "webassembly", derive(tsify::Tsify))]
#[cfg_attr(feature = "webassembly", tsify(into_wasm_abi, from_wasm_abi))]
pub enum HostTreatment {
    Treatment(Identifier),
    Direct,
}

impl From<&EngineHostTreatment> for HostTreatment {
    fn from(host_treatment: &EngineHostTreatment) -> Self {
        match host_treatment {
            EngineHostTreatment::Treatment(treatment) => {
                HostTreatment::Treatment(treatment.identifier().into())
            }
            EngineHostTreatment::Direct => HostTreatment::Direct,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "webassembly", derive(tsify::Tsify))]
#[cfg_attr(feature = "webassembly", tsify(into_wasm_abi, from_wasm_abi))]
pub struct InfoTrack {
    pub id: u64,
    pub parent_id: Option<u64>,
    pub ancestry_level: u64,
    pub results: Option<TrackResult>,
}

impl From<&EngineInfoTrack> for InfoTrack {
    fn from(info_track: &EngineInfoTrack) -> Self {
        Self {
            id: info_track.id as u64,
            parent_id: info_track.parent_id.map(|id| id as u64),
            ancestry_level: info_track.ancestry_level,
            results: info_track.results.as_ref().map(TrackResult::from),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[cfg_attr(feature = "webassembly", derive(tsify::Tsify))]
#[cfg_attr(feature = "webassembly", tsify(into_wasm_abi, from_wasm_abi))]
pub enum TrackResult {
    AllOk,
    NotAllOk,
}

impl From<&EngineTrackResult> for TrackResult {
    fn from(track_result: &EngineTrackResult) -> Self {
        match track_result {
            EngineTrackResult::AllOk(_) => TrackResult::AllOk,
            EngineTrackResult::NotAllOk(_, _) => TrackResult::NotAllOk,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[cfg_attr(feature = "webassembly", derive(tsify::Tsify))]
#[cfg_attr(feature = "webassembly", tsify(into_wasm_abi, from_wasm_abi))]

pub enum TrackCreation {
    Direct,
    Source {
        source: String,
        model_id: u64,
        parameters: BTreeMap<String, RawValue>,
        contexts: Vec<Identifier>,
    },
}

impl TrackCreation {
    fn mask_texts(&mut self, mask: TextMask<'_>) {
        match self {
            TrackCreation::Direct => {}
            TrackCreation::Source {
                source,
                model_id: _,
                parameters,
                contexts: _,
            } => {
                mask_text(source, mask);
                mask_values(parameters, mask);
            }
        }
    }
}

impl From<&EngineTrackCreation> for TrackCreation {
    fn from(track_creation: &EngineTrackCreation) -> Self {
        match track_creation {
            EngineTrackCreation::Direct => TrackCreation::Direct,
            EngineTrackCreation::Source {
                source,
                model_id,
                parameters,
                contexts,
            } => TrackCreation::Source {
                source: source.clone(),
                model_id: *model_id as u64,
                parameters: parameters
                    .iter()
                    .map(|(name, value)| (name.clone(), value.into()))
                    .collect(),
                contexts: contexts
                    .iter()
                    .map(|context| context.descriptor().identifier().into())
                    .collect(),
            },
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[cfg_attr(feature = "webassembly", derive(tsify::Tsify))]
#[cfg_attr(feature = "webassembly", tsify(into_wasm_abi, from_wasm_abi))]
pub enum DataContent {
    Undetailed,
    Count { count: u64 },
    Values { values: Vec<RawValue> },
}

impl DataContent {
    fn mask_texts(&mut self, mask: TextMask<'_>) {
        match self {
            DataContent::Undetailed => {}
            DataContent::Count { count: _ } => {}
            DataContent::Values { values } => {
                values.iter_mut().for_each(|value| value.mask_texts(mask))
            }
        }
    }
}

impl From<&EngineDataContent> for DataContent {
    fn from(data_content: &EngineDataContent) -> Self {
        match data_content {
            EngineDataContent::Undetailed => DataContent::Undetailed,
            EngineDataContent::Count { count } => DataContent::Count {
                count: *count as u64,
            },
            EngineDataContent::Values { values } => DataContent::Values {
                values: values.iter().map(|value| value.into()).collect(),
            },
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "webassembly", derive(tsify::Tsify))]
#[cfg_attr(feature = "webassembly", tsify(into_wasm_abi, from_wasm_abi))]
pub struct ContextualEnvironment {
    pub track_id: u64,
    pub contexts: BTreeMap<String, Identifier>,
    pub variables: BTreeMap<String, RawValue>,
}

impl ContextualEnvironment {
    fn mask_texts(&mut self, mask: TextMask<'_>) {
        let ContextualEnvironment {
            track_id: _,
            contexts: _,
            variables,
        } = self;
        mask_values(variables, mask);
    }
}

impl From<&EngineContextualEnvironment> for ContextualEnvironment {
    fn from(contextual_environment: &EngineContextualEnvironment) -> Self {
        Self {
            track_id: contextual_environment.track_id() as u64,
            contexts: contextual_environment
                .contexts()
                .iter()
                .map(|(name, context)| (name.clone(), context.descriptor().identifier().into()))
                .collect(),
            variables: contextual_environment
                .variables()
                .iter()
                .map(|(name, value)| (name.clone(), value.into()))
                .collect(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "webassembly", derive(tsify::Tsify))]
#[cfg_attr(feature = "webassembly", tsify(into_wasm_abi, from_wasm_abi))]

pub struct TransmissionDetails {
    pub treatment: Identifier,
    pub host_treatment: HostTreatment,
    pub host_build: Option<u64>,
    pub build_id: u64,
    pub label: String,
    pub name: String,
}

impl TransmissionDetails {
    fn mask_texts(&mut self, mask: TextMask<'_>) {
        let TransmissionDetails {
            treatment: _,
            host_treatment: _,
            host_build: _,
            build_id: _,
            label,
            name: _,
        } = self;
        mask_text(label, mask);
    }
}

impl From<&EngineTransmissionDetails> for TransmissionDetails {
    fn from(details: &EngineTransmissionDetails) -> Self {
        Self {
            treatment: details.treatment.identifier().into(),
            host_treatment: (&details.host_treatment).into(),
            host_build: details.host_build.map(|id| id as u64),
            build_id: details.build_id as u64,
            label: details.label.clone(),
            name: details.name.clone(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{DataType, SecretPolicy};

    const SECRET: &str = "sentinel-secret-value";

    fn mask(text: &str) -> Cow<'_, str> {
        if text.contains(SECRET) {
            Cow::Owned(text.replace(SECRET, "<secret \"token\">"))
        } else {
            Cow::Borrowed(text)
        }
    }

    fn identifier() -> Identifier {
        "std/test::Thing".parse().unwrap()
    }

    /// Text holding the secret, as found in a free text field.
    fn text() -> String {
        format!("before \"{SECRET}\"\nafter\\")
    }

    fn value() -> RawValue {
        RawValue::Vec(vec![
            RawValue::String(text()),
            RawValue::Option(Some(Box::new(RawValue::String(text())))),
            RawValue::Secret {
                name: "token".to_string(),
                datatype: DataType::String,
                policy: SecretPolicy {
                    transmission: crate::SecretTransmission::Local,
                    reveal: crate::SecretReveal::Any,
                    plain_reveal: false,
                },
                locator: None,
                value: Some(crate::SecretValue(Box::new(RawValue::String(text())))),
            },
            RawValue::U8(1),
        ])
    }

    fn values() -> BTreeMap<String, RawValue> {
        BTreeMap::from([("param".to_string(), value())])
    }

    fn details() -> TransmissionDetails {
        TransmissionDetails {
            treatment: identifier(),
            host_treatment: HostTreatment::Direct,
            host_build: None,
            build_id: 1,
            label: text(),
            name: "port".to_string(),
        }
    }

    fn data() -> DataContent {
        DataContent::Values {
            values: vec![value()],
        }
    }

    fn event(kind: EventKind) -> Event {
        Event {
            timestamp: Utc::now(),
            kind,
        }
    }

    /// One event of each kind, with the secret in every field holding free text.
    fn events() -> Vec<Event> {
        let kinds = vec![
            EventKind::ModelBuilt {
                model: identifier(),
                parameters: values(),
                host_treatment: HostTreatment::Direct,
                host_build: None,
                label: text(),
            },
            EventKind::ModelAdded {
                model_id: 1,
                model: identifier(),
            },
            EventKind::ContinuousModelsStarted,
            EventKind::ContinuousModelsFinished,
            EventKind::TreatmentBuilt {
                treatment: identifier(),
                environment: ContextualEnvironment {
                    track_id: 1,
                    contexts: BTreeMap::new(),
                    variables: values(),
                },
                host_treatment: HostTreatment::Direct,
                host_build: None,
                build_id: 1,
                label: text(),
            },
            EventKind::TrackAdded {
                info: InfoTrack {
                    id: 1,
                    parent_id: None,
                    ancestry_level: 0,
                    results: None,
                },
                creation: TrackCreation::Source {
                    source: text(),
                    model_id: 1,
                    parameters: values(),
                    contexts: vec![identifier()],
                },
            },
            EventKind::TrackFinished {
                info: InfoTrack {
                    id: 1,
                    parent_id: None,
                    ancestry_level: 0,
                    results: Some(TrackResult::AllOk),
                },
            },
            EventKind::TreatmentStarted {
                treatment: identifier(),
                host_treatment: HostTreatment::Direct,
                host_build: None,
                build_id: 1,
                track_id: 1,
                label: text(),
            },
            EventKind::TreatmentFinished {
                treatment: identifier(),
                host_treatment: HostTreatment::Direct,
                host_build: None,
                build_id: 1,
                track_id: 1,
                label: text(),
            },
            EventKind::DataSent {
                output: details(),
                track_id: 1,
                data: data(),
            },
            EventKind::DataTransmitted {
                output: details(),
                input: details(),
                track_id: 1,
                data: data(),
            },
            EventKind::DataReceived {
                input: details(),
                track_id: 1,
                data: data(),
            },
            EventKind::OutputClosed {
                output: details(),
                track_id: 1,
            },
            EventKind::InputClosed {
                input: details(),
                track_id: 1,
            },
            EventKind::SecretRevealed {
                secret_id: 1,
                secret_name: "token".to_string(),
                element: identifier(),
                label: Some(text()),
                track_id: None,
            },
            EventKind::SecretTransmitted {
                secret_id: 1,
                secret_name: "token".to_string(),
                element: identifier(),
                label: Some(text()),
                track_id: None,
                transmission: text(),
            },
            EventKind::SecretDenied {
                secret_id: 1,
                secret_name: "token".to_string(),
                element: identifier(),
                label: Some(text()),
                track_id: None,
                reason: text(),
            },
            EventKind::SecretResolveFailed {
                secret_id: 1,
                secret_name: "token".to_string(),
                element: identifier(),
                label: Some(text()),
                track_id: None,
                error: text(),
            },
        ];
        let mut events: Vec<Event> = kinds.into_iter().map(event).collect();
        let nested: Vec<Event> = events
            .iter()
            .cloned()
            .map(|event| {
                self::event(EventKind::Distant {
                    run_id: Uuid::new_v4(),
                    event: Box::new(event),
                })
            })
            .collect();
        events.extend(nested);
        events
    }

    /// Tells if the event kind holds free texts, where the secret is planted.
    fn has_text(kind: &EventKind) -> bool {
        match kind {
            EventKind::Distant { event, .. } => has_text(&event.kind),
            EventKind::ModelAdded { .. }
            | EventKind::ContinuousModelsStarted
            | EventKind::ContinuousModelsFinished
            | EventKind::TrackFinished { .. } => false,
            _ => true,
        }
    }

    #[test]
    fn masks_every_text_of_every_event_kind() {
        for mut event in events() {
            let has_text = has_text(&event.kind);
            if has_text {
                // Serialized texts are JSON-escaped, so the quotes and line breaks around the secret differ.
                let before = serde_json::to_string(&event).unwrap();
                assert!(before.contains(SECRET), "secret not planted in {before}");
            }

            DistantEvent::mask_texts(&mut event, &mask);

            let after = serde_json::to_string(&event).unwrap();
            assert!(!after.contains(SECRET), "secret remains in {after}");
            let rebuilt: Event = serde_json::from_str(&after).unwrap();
            assert_eq!(rebuilt, event);
        }
    }

    #[test]
    fn masked_texts_keep_the_quotes_and_line_breaks_around() {
        let mut event = event(EventKind::SecretDenied {
            secret_id: 1,
            secret_name: "token".to_string(),
            element: identifier(),
            label: None,
            track_id: None,
            reason: text(),
        });
        event.mask_texts(&mask);
        match event.kind {
            EventKind::SecretDenied { reason, .. } => {
                assert_eq!(reason, "before \"<secret \"token\">\"\nafter\\")
            }
            other => panic!("unexpected event {other:?}"),
        }
    }

    #[test]
    fn structural_elements_are_not_masked() {
        fn mask_all(_: &str) -> Cow<'_, str> {
            Cow::Owned("masked".to_string())
        }
        let mut event = event(EventKind::SecretRevealed {
            secret_id: 1,
            secret_name: "token".to_string(),
            element: identifier(),
            label: None,
            track_id: Some(1),
        });
        let expected = event.clone();
        event.mask_texts(&mask_all);
        assert_eq!(event, expected);
    }
}
