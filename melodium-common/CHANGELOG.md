
# Changelog

## Unreleased

- Adding `SecretsAccess::masker`, and `RevealedValues::mask`, masking the revealed values in texts that do not go to the log (#216).

## [v0.11.1] (2026-11-06)

- Adding `SecretSource::masked_values`, values a source masks from its registration, empty by default (#154).
- Adding `Model::source_inherits_contexts` to model descriptors, false by default (#167).
- Giving the types of generic sources to models in `Model::invoke_source`, and making tracks only for the entries of given types in `World::create_track`, breaking for implementors of both (#166).
- Adding `SecretsAccess::revealed_scan`, searching the values the engine revealed in data given chunk by chunk, values across chunks included, such as files leaving it, through `SecretsHost::revealed_values` and the `RevealedValues` trait (#162).
- Adding `SecretSource::shutdown`, called when the engine ends, for sources to wipe what they keep (#150).

## [v0.11.0] (2026-10-15)

- Adding the `Secret<T>` type (`Value::Secret`, `DataType::Secret`): sensitive values holding where they come from (a locator, a derivation or an inline value), revealed only through the `SecretsAccess` the engine gives to elements declaring it, following their policy (transmission, reveal, plain reveal) (#133, #134, #135).
- Adding the `SecretSource` (that can refuse plain reveal) and `SecretDerivation` traits, and the secret audit (`SecretAudit`) (#134, #135).
- Adding `SecretsAccess::transmit` for secrets sent to distant engines, and `SecretWire` for secrets held inside data values (#139, #136).
- Adding the `wipe` module: plaintext held from secrets is overwritten once not needed, and before the process exits (#140).
- Adding the `secrets_access` declaration to treatment and model descriptors, and `SecretsHost`, the engine side of secrets, never given to elements (#134).
- Breaking: `Treatment::prepare` takes a weak reference to the world and the `SecretsAccess` of the treatment, and the `Model` trait has `set_secrets_access` and `register_secret_sources` (#134).
- `World::wait_no_more_tracks` also waits for every other continuous task to end or wait the same way, and is expected to be waited for by continuous tasks only (#147).

## [v0.10.4] (2026-09-24)

- No changes in this crate.

## [v0.10.3] (2026-09-08)

- Adding `Value::Packed`, a packed representation for homogeneous scalar arrays (`byte`, numeric, `bool`, `char` vectors), avoiding the per-element `Value` enum overhead a boxed `Vec<Value>` costs (#116).
- Adding panic-free `InputExt`/`OutputExt` (`recv_one_as`, `recv_many_as`, `send_one_as`, `send_many_as`) for casting to/from a concrete type without risking a panic on a type mismatch (#119).
- Adding `Value::estimated_size`, a cheap memory-footprint estimate used to bound transmission buffering.
- Adding `Value::try_data` as a more ergonomic entry point to `GetData`.
- Generating `TransmissionValue`'s per-type conversions instead of hand-duplicating them (#120).

## [v0.10.2] (2026-08-04)

- Adding `World::wait_no_more_tracks` to let continuous tasks detect that no track will ever run again, instead of relying on an arbitrary timeout.
- Fixing multiline string display for values starting with `{` or ending with `}`.

## [v0.10.1] (2026-05-29)

- No changes in this crate.

## [v0.10.0] (2026-03-02)

- Adding debug support to treatment executive.

## [v0.9.2] (2026-01-15)

- No changes in this crate.

## [v0.9.0]

- Adding Deserialize trait.

## [v0.8.0]

- Adding custom data types management.
- Adding generics management.
- Adding traits management.
- Source treatments can have `const` parameters.
- Including attributes.

## [v0.7.2]

- Managing no-data case in transmission.

## [v0.7.0]

- Adding Status for better error management.
- Improving user display of elements.
- Improving LoadingError details.
- Buildable descriptors are able to tell if they depends on identified element.

## [v0.6.1]

- Adding parsing function to Identifier.

## [v0.6.0]

First release.
