
# Changelog

## [Unreleased]

- Breaking: `EventKind::Distant` holds the event of the distant engine (`event: Box<Event>`) instead of its JSON text. `Event` implements `DistantEvent`, masking the free texts of the event and of the events it holds (#187).

## [v0.11.0] (2026-10-15)

- Adding secrets to `RawValue`, `DataType`, `DescribedType` and debug events. Secrets carry their value only when sent by value to a distant engine (`RawValue::to_wire`, `RawValue::from_wire`, `SecretValue`) (#133, #139).

## [v0.10.4] (2026-09-24)

- No changes in this crate.

## [v0.10.3] (2026-09-08)

- Adding a wire-serializable `TransmissionValue`, keeping a whole stream batch as one CBOR-encoded unit instead of re-encoding it tick by tick (#114).
- Exposing `ContextualEnvironment`, `DataContent`, `EventKind`, `HostTreatment`, `InfoTrack`, `TrackCreation`, `TrackResult`, and `TransmissionDetails`, and making `ContextualEnvironment`'s fields public.

## [v0.10.2] (2026-08-04)

- No changes in this crate.

## [v0.10.1] (2026-05-29)

- No changes in this crate.

## [v0.10.0] (2026-03-02)

- Adding debug data structures.
- Adding execution reporting structures.
- Enabling reporting for distributed execution.

## [v0.9.0]

First release.
