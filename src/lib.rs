use std::{collections::BTreeSet, fmt};

/// The three event kinds admitted by the standalone v1 fixture format.
#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum Kind {
    Send,
    Receive,
    Timer,
}

impl Kind {
    fn label(self) -> &'static str {
        match self {
            Self::Send => "send",
            Self::Receive => "receive",
            Self::Timer => "timer",
        }
    }

    fn parse(text: &str) -> Result<Self, &'static str> {
        match text {
            "send" => Ok(Self::Send),
            "receive" => Ok(Self::Receive),
            "timer" => Ok(Self::Timer),
            _ => Err("unknown event kind"),
        }
    }
}

/// A decoded v1 event. Identifiers are local to one event stream.
#[derive(Debug, PartialEq, Eq)]
pub struct Event<'a> {
    pub tick: u64,
    pub id: u64,
    pub actor: &'a str,
    pub kind: Kind,
    pub cause: Option<u64>,
}

impl<'a> Event<'a> {
    pub fn decode(text: &'a str) -> Result<Self, &'static str> {
        if text.len() > MAX_STREAM_BYTES {
            return Err("event exceeds byte limit");
        }
        // Inspect at most seven tokens; malformed input cannot allocate a
        // vector of every whitespace-separated field.
        let mut fields = text.split_ascii_whitespace();
        let (Some("v1"), Some(tick), Some(id), Some(actor), Some(kind), Some(cause), None) = (
            fields.next(),
            fields.next(),
            fields.next(),
            fields.next(),
            fields.next(),
            fields.next(),
            fields.next(),
        ) else {
            return Err("expected v1 TICK ID ACTOR KIND CAUSE");
        };
        let tick = tick.parse().map_err(|_| "invalid tick")?;
        let positive_id = |value: &str| {
            value
                .parse::<u64>()
                .ok()
                .filter(|n| *n != 0)
                .ok_or("invalid positive event ID")
        };
        let id = positive_id(id)?;
        if !actor
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'_' | b'-' | b'.'))
        {
            return Err("invalid actor identifier");
        }
        let cause = if cause == "-" {
            None
        } else {
            Some(positive_id(cause)?)
        };
        Ok(Self {
            tick,
            id,
            actor,
            kind: Kind::parse(kind)?,
            cause,
        })
    }
}

impl fmt::Display for Event<'_> {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            out,
            "v1 {} {} {} {} ",
            self.tick,
            self.id,
            self.actor,
            self.kind.label()
        )?;
        match self.cause {
            Some(id) => write!(out, "{id}"),
            None => out.write_str("-"),
        }
    }
}

/// Maximum accepted encoded stream size in bytes, including comments and whitespace.
pub const MAX_STREAM_BYTES: usize = 1024 * 1024;

/// Validate a bounded, complete stream before returning records.
pub fn decode_stream(input: &str) -> Result<Vec<Event<'_>>, String> {
    if input.len() > MAX_STREAM_BYTES {
        return Err("event stream exceeds byte limit".into());
    }
    let mut records = Vec::new();
    let mut known = BTreeSet::new();
    let mut last_tick = 0;
    for (line, text) in input.lines().enumerate() {
        let text = text.trim();
        if text.is_empty() || text.starts_with('#') {
            continue;
        }
        let error = |message| format!("line {}: {message}", line + 1);
        let event = Event::decode(text).map_err(error)?;
        if event.tick < last_tick {
            return Err(error("tick regressed"));
        }
        if event.cause.is_some_and(|cause| !known.contains(&cause)) {
            return Err(error("cause is not an earlier event"));
        }
        if !known.insert(event.id) {
            return Err(error("duplicate event ID"));
        }
        last_tick = event.tick;
        records.push(event);
    }
    Ok(records)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trips_correlated_events() {
        let source = "v1 1 8 publisher send -\nv1 2 9 worker receive 8";
        let events = decode_stream(source).unwrap();
        assert_eq!(events[1].cause, Some(8));
        assert_eq!(
            events
                .iter()
                .map(ToString::to_string)
                .collect::<Vec<_>>()
                .join("\n"),
            source
        );
    }

    #[test]
    fn library_enforces_byte_limit_before_parsing() {
        let exact = " ".repeat(MAX_STREAM_BYTES);
        assert!(decode_stream(&exact).unwrap().is_empty());
        let oversized = " ".repeat(MAX_STREAM_BYTES + 1);
        assert!(decode_stream(&oversized).is_err());
        let unicode = "β".repeat(MAX_STREAM_BYTES / 2 + 1);
        assert!(decode_stream(&unicode).is_err());
        let mut valid_prefix = String::from("v1 1 1 actor send -\n");
        valid_prefix.push_str(&" ".repeat(MAX_STREAM_BYTES));
        assert!(decode_stream(&valid_prefix).is_err());
    }

    #[test]
    fn standalone_decoder_has_same_byte_budget_and_exact_arity() {
        let valid = "v1 1 1 a send -";
        let exact = format!("{valid}{}", " ".repeat(MAX_STREAM_BYTES - valid.len()));
        assert!(Event::decode(&exact).is_ok());
        assert!(Event::decode(&(exact + " ")).is_err());
        assert!(Event::decode(&format!("{valid} extra")).is_err());
        assert!(Event::decode(&"x ".repeat(MAX_STREAM_BYTES / 2)).is_err());
        assert!(Event::decode("v1 1 1 a send").is_err());
        assert!(Event::decode("v1\t1\t1\ta\tsend\t-").is_ok());
    }

    #[test]
    fn rejects_dangling_cause_and_duplicate_ids() {
        assert!(decode_stream("v1 1 1 a receive 1").is_err());
        assert!(decode_stream("v1 1 1 a send -\nv1 2 1 a timer -").is_err());
    }
}

pub mod evidence {
    //! Candidate host-only evidence admission; not an authenticated wire format.

    #[derive(Clone, Debug, PartialEq, Eq)]
    pub struct Build<'a> {
        pub source: &'a str,
        pub compiler: &'a str,
        pub configuration: &'a str,
        pub artifact: &'a str,
        pub semantic_manifest: &'a str,
        pub backend: &'a str,
        pub target: &'a str,
    }

    fn digest(value: &str) -> bool {
        value.len() == 64
            && value
                .bytes()
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
    }

    fn token(value: &str) -> bool {
        !value.is_empty()
            && value.len() <= 128
            && value
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-'))
    }

    impl Build<'_> {
        fn valid(&self) -> bool {
            [
                self.source,
                self.compiler,
                self.configuration,
                self.artifact,
                self.semantic_manifest,
            ]
            .into_iter()
            .all(digest)
                && token(self.backend)
                && token(self.target)
        }
    }

    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub enum Completeness {
        Complete,
        Partial,
        Unsupported,
    }

    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub enum Admission {
        JoinableObservation,
        Unknown,
        Stale,
        Invalid,
    }

    /// Compare caller-supplied SHA-256 identities, not merely source revisions.
    /// A complete observation is not a proof, and this does not authenticate
    /// a producer, digest contents, or establish completeness.
    pub fn admit_observation(
        expected: &Build<'_>,
        expected_run: &str,
        actual: &Build<'_>,
        actual_run: &str,
        completeness: Completeness,
    ) -> Admission {
        if !expected.valid() || !actual.valid() || !token(expected_run) || !token(actual_run) {
            return Admission::Invalid;
        }
        if expected != actual || expected_run != actual_run {
            return Admission::Stale;
        }
        match completeness {
            Completeness::Complete => Admission::JoinableObservation,
            Completeness::Partial | Completeness::Unsupported => Admission::Unknown,
        }
    }

    /// Candidate identity of a semantic query result, bound to a single
    /// immutable publication. The store token identifies a non-reused store
    /// lifetime, not a file path; the unit token is opaque, not a source path.
    /// Epoch and request are positive and must not be reused within their
    /// scopes. This API compares asserted identities; it does not allocate
    /// them, authenticate a producer, or provide atomic database publication.
    #[derive(Clone, Debug, PartialEq, Eq)]
    pub struct SemanticQuery<'a> {
        pub build: Build<'a>,
        pub store: &'a str,
        pub unit: &'a str,
        pub epoch: u64,
        pub request: u64,
    }

    impl SemanticQuery<'_> {
        fn valid(&self) -> bool {
            self.build.valid()
                && token(self.store)
                && token(self.unit)
                && self.epoch != 0
                && self.request != 0
        }
    }

    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub enum QueryAdmission {
        JoinableResult,
        Unknown,
        Stale,
        Invalid,
    }

    /// Compare the identity captured by a response to the currently active
    /// request and publication, including the epoch even if the source bytes
    /// returned to an older revision. Callers must obtain the active identity
    /// and publish/use the result within an appropriate atomic boundary.
    pub fn admit_semantic_query(
        active: &SemanticQuery<'_>,
        response: &SemanticQuery<'_>,
        completeness: Completeness,
    ) -> QueryAdmission {
        if !active.valid() || !response.valid() {
            return QueryAdmission::Invalid;
        }
        if active != response {
            return QueryAdmission::Stale;
        }
        match completeness {
            Completeness::Complete => QueryAdmission::JoinableResult,
            Completeness::Partial | Completeness::Unsupported => QueryAdmission::Unknown,
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        const A: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
        const B: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";

        fn build() -> Build<'static> {
            Build {
                source: A,
                compiler: A,
                configuration: A,
                artifact: A,
                semantic_manifest: A,
                backend: "rs",
                target: "wasm32",
            }
        }

        #[test]
        fn rejects_every_mixed_identity_and_incomplete_observation() {
            let expected = build();
            for mask in 0u16..256 {
                let change = |bit: u32| if mask & (1 << bit) == 0 { A } else { B };
                let actual = Build {
                    source: change(0),
                    compiler: change(1),
                    configuration: change(2),
                    artifact: change(3),
                    semantic_manifest: change(4),
                    backend: if mask & 32 == 0 { "rs" } else { "java" },
                    target: if mask & 64 == 0 { "wasm32" } else { "native" },
                };
                let run = if mask & 128 == 0 { "run-1" } else { "run-2" };
                for complete in [
                    Completeness::Complete,
                    Completeness::Partial,
                    Completeness::Unsupported,
                ] {
                    let want = match (mask, complete) {
                        (0, Completeness::Complete) => Admission::JoinableObservation,
                        (0, _) => Admission::Unknown,
                        _ => Admission::Stale,
                    };
                    assert_eq!(
                        admit_observation(&expected, "run-1", &actual, run, complete),
                        want
                    );
                }
            }
        }

        #[test]
        fn rejects_malformed_even_if_both_identities_match() {
            for invalid in [
                "",
                "abc",
                "AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA",
            ] {
                let mut identity = build();
                identity.artifact = invalid;
                assert_eq!(
                    admit_observation(&identity, "run", &identity, "run", Completeness::Complete),
                    Admission::Invalid
                );
            }
            let identity = build();
            assert_eq!(
                admit_observation(&identity, "a\nb", &identity, "a\nb", Completeness::Complete),
                Admission::Invalid
            );
        }
        fn query() -> SemanticQuery<'static> {
            SemanticQuery {
                build: build(),
                store: "store-1",
                unit: "unit-1",
                epoch: 1,
                request: 1,
            }
        }

        #[test]
        fn semantic_query_identity_exhaustive_mismatch_masks() {
            let active = query();
            for mask in 0u16..2048 {
                let digest = |bit: u32| if mask & (1 << bit) == 0 { A } else { B };
                let response = SemanticQuery {
                    build: Build {
                        source: digest(0),
                        compiler: digest(1),
                        configuration: digest(2),
                        artifact: digest(3),
                        semantic_manifest: digest(4),
                        backend: if mask & 32 == 0 { "rs" } else { "java" },
                        target: if mask & 64 == 0 { "wasm32" } else { "native" },
                    },
                    store: if mask & 128 == 0 { "store-1" } else { "store-2" },
                    unit: if mask & 256 == 0 { "unit-1" } else { "unit-2" },
                    epoch: if mask & 512 == 0 { 1 } else { 2 },
                    request: if mask & 1024 == 0 { 1 } else { 2 },
                };
                for complete in [
                    Completeness::Complete,
                    Completeness::Partial,
                    Completeness::Unsupported,
                ] {
                    let expected = match (mask, complete) {
                        (0, Completeness::Complete) => QueryAdmission::JoinableResult,
                        (0, _) => QueryAdmission::Unknown,
                        _ => QueryAdmission::Stale,
                    };
                    assert_eq!(
                        admit_semantic_query(&active, &response, complete),
                        expected,
                        "mask={mask} completeness={complete:?}"
                    );
                }
            }
        }

        #[test]
        fn rejects_revision_aba_and_restarted_store() {
            let old = query();
            let mut active = old.clone();
            active.build.source = B;
            active.epoch = 2;
            assert_eq!(
                admit_semantic_query(&active, &old, Completeness::Complete),
                QueryAdmission::Stale
            );
            active.build.source = A;
            active.epoch = 3;
            assert_eq!(
                admit_semantic_query(&active, &old, Completeness::Complete),
                QueryAdmission::Stale
            );
            active = old.clone();
            active.store = "store-2";
            assert_eq!(
                admit_semantic_query(&active, &old, Completeness::Complete),
                QueryAdmission::Stale
            );
        }

        #[test]
        fn rejects_invalid_identities_before_join() {
            let good = query();
            let mut bad = good.clone();
            for field in 0..4 {
                match field {
                    0 => bad.epoch = 0,
                    1 => bad.request = 0,
                    2 => bad.store = "",
                    _ => bad.unit = "invalid/unit",
                }
                assert_eq!(
                    admit_semantic_query(&bad, &bad, Completeness::Complete),
                    QueryAdmission::Invalid
                );
                assert_eq!(
                    admit_semantic_query(&good, &bad, Completeness::Complete),
                    QueryAdmission::Invalid
                );
                bad = good.clone();
            }
        }
    }
}
