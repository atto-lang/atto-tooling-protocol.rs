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
        let fields: Vec<_> = text.split_ascii_whitespace().collect();
        let ["v1", tick, id, actor, kind, cause] = fields.as_slice() else {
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
        let cause = if *cause == "-" {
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

/// Validate a complete stream before returning any decoded records.
pub fn decode_stream(input: &str) -> Result<Vec<Event<'_>>, String> {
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
    fn rejects_dangling_cause_and_duplicate_ids() {
        assert!(decode_stream("v1 1 1 a receive 1").is_err());
        assert!(decode_stream("v1 1 1 a send -\nv1 2 1 a timer -").is_err());
    }
}
