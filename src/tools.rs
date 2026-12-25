//! Offers the functions of `logic::tools` to AI agents as `soulsweep:tools`, which SoulMCP
//! reads. Without a reader nothing happens. They remove the way the commands do.
//!
//! A function answers with fields, or with `refused` and `text` when nothing has changed. An
//! error means that the call itself was wrong.

mod reload;
mod removing;
mod status;

use std::collections::BTreeMap;
use std::sync::Arc;

use soulshale_plugin::calls::{Answer, Call, Data};
use soulshale_plugin::{Concurrent, Ctx, Error, Load, Result, data};

use crate::SoulSweep;
use crate::logic::tools::{self, GUIDE, Id, Input, Kind, TOOLS, Tool};
use crate::state::{State, Work};

/// The version of the agreement followed.
const VERSION: (u32, u32) = (1, 2);

/// Why a function gives no answer.
enum No {
    /// Nothing has changed; a reason and a sentence for the agent.
    Refused(&'static str, String),
    /// The call was wrong.
    Broken(Error),
}

impl From<Error> for No {
    fn from(error: Error) -> Self {
        No::Broken(error)
    }
}

type Done = std::result::Result<Data, No>;

fn count(n: impl TryInto<i64>) -> i64 {
    n.try_into().unwrap_or(i64::MAX)
}

/// Who calls, for the log: the plugin the server vouches for, and the agent it names.
fn caller(call: &Call<'_>) -> String {
    let by = call.data().field("_by");
    let agent = by.and_then(|by| by.get::<String>("agent").ok());
    match agent {
        Some(agent) => format!("{} (agent {})", call.caller(), tools::spoken(&agent)),
        None => call.caller().to_owned(),
    }
}

/// `_by` can limit what a call may do: to say it beforehand only, or to one player, an area or a
/// number of blocks. No function here can keep to that, so none does anything then.
fn unheeded(request: &Data) -> Option<No> {
    let by = request.field("_by")?;
    let asks = |name| !matches!(by.field(name), None | Some(Data::Null));
    if !matches!(
        by.field("preview"),
        None | Some(Data::Null | Data::Bool(false))
    ) {
        return Some(No::Refused("no-preview", "There is no preview.".to_owned()));
    }
    ["player", "area", "blocks"].into_iter().any(asks).then(|| {
        let why = "This function cannot keep to _by.player, _by.area or _by.blocks.";
        No::Refused("not-heeded", why.to_owned())
    })
}

/// What goes back to the caller.
fn reply(done: Done) -> Result<Data> {
    match done {
        Ok(answer) => Ok(answer),
        Err(No::Refused(reason, text)) => Ok(data!({ "refused": reason, "text": text })),
        Err(No::Broken(error)) => Err(error),
    }
}

/// Sends the answer of work that is over; whoever asked may not be waiting any more.
fn send(answer: Answer, done: Done) {
    if let Err(e) = answer.send(reply(done)) {
        soulshale_plugin::debug!("nobody waits for the answer: {e}");
    }
}

/// Starts a function that removes or reads files: it answers when that is done.
fn start(state: &Arc<State>, tool: &Tool, call: &Call<'_>, answer: Answer) -> Result<()> {
    if let Some(no) = unheeded(call.data()) {
        send(answer, Err(no));
        return Ok(());
    }
    let who = caller(call);
    match tool.id {
        Id::Sweep => removing::start(state, call.data(), Work::Sweep, who, answer),
        Id::Limits => removing::start(state, call.data(), Work::Limits, who, answer),
        Id::Reload => reload::start(state, &who, answer),
        Id::Status => Err(Error::msg("this function answers at once")),
    }
}

/// The JSON Schema of one input.
fn schema(input: Input) -> Data {
    let text = input.text;
    match input.kind {
        Kind::World => data!({ "type": "string", "format": "world", "description": text }),
        Kind::Whole(least, most) => data!({
            "type": "integer", "minimum": least, "maximum": most, "description": text,
        }),
    }
}

/// A function as `describe` lists it.
fn listed(tool: &Tool) -> Data {
    let properties: BTreeMap<String, Data> = tool
        .input
        .iter()
        .map(|input| (input.name.to_owned(), schema(*input)))
        .collect();
    let required: Vec<&str> = tool
        .input
        .iter()
        .filter(|input| input.required)
        .map(|input| input.name)
        .collect();
    data!({
        "name": tool.name,
        "text": tool.text,
        "class": tool.class.word(),
        // No function tells about players or returns texts they have chosen.
        "private": false,
        "foreign": false,
        "input": data!({
            "type": "object",
            "properties": Data::Fields(properties),
            "required": required,
            "additionalProperties": false,
        }),
    })
}

fn describe() -> Data {
    let listed: Vec<Data> = TOOLS.iter().map(listed).collect();
    data!({ "guide": GUIDE, "tools": listed })
}

/// Offers the interface; the server withdraws it when the plugin stops or is reloaded.
pub fn register(load: &mut Load<SoulSweep, Concurrent>) -> Result<()> {
    let mut offer = load.offer("soulsweep:tools", VERSION);
    for tool in TOOLS {
        // None is open: a plugin in a sandbox needs the owner's approval for all of them.
        offer = match tool.id {
            Id::Status => offer.restricted(tool.name, |this: &SoulSweep, _: &Ctx<'_>, call| {
                let done = match unheeded(call.data()) {
                    Some(no) => Err(no),
                    None => status::status(&this.state, call.data()),
                };
                reply(done)
            }),
            _ => offer.restricted_later(tool.name, move |this, _, call, answer| {
                start(&this.state, tool, call, answer)
            }),
        };
    }
    offer
        .open("describe", |_: &SoulSweep, _, _| Ok(describe()))
        .register()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_no_function_can_keep_to_is_refused() {
        let refused = |by: Data| {
            let request = data!({ "world": "minecraft:overworld", "_by": by });
            match unheeded(&request) {
                Some(No::Refused(reason, _)) => Some(reason),
                _ => None,
            }
        };
        assert_eq!(refused(data!({ "agent": "a", "confirmed": true })), None);
        assert_eq!(refused(data!({ "preview": false })), None);
        assert_eq!(refused(data!({ "preview": true })), Some("no-preview"));
        assert_eq!(refused(data!({ "preview": "yes" })), Some("no-preview"));
        assert_eq!(refused(data!({ "player": "Ann" })), Some("not-heeded"));
        assert_eq!(refused(data!({ "area": data!({}) })), Some("not-heeded"));
        assert_eq!(refused(data!({ "blocks": 5 })), Some("not-heeded"));
    }

    #[test]
    fn the_description_lists_every_function_with_its_schema() {
        let described = describe();
        let listed: Vec<Data> = described.get("tools").unwrap();
        assert_eq!(listed.len(), TOOLS.len());
        let sweep = listed
            .iter()
            .find(|tool| tool.get::<String>("name").unwrap() == "sweep")
            .unwrap();
        assert_eq!(sweep.get::<String>("class").unwrap(), "danger");
        let input: Data = sweep.get("input").unwrap();
        let required: Vec<String> = input.get("required").unwrap();
        assert_eq!(required, ["world"]);
        let properties: Data = input.get("properties").unwrap();
        let world: Data = properties.get("world").unwrap();
        assert_eq!(world.get::<String>("format").unwrap(), "world");
        // The reader takes at most 64 kB.
        assert!(described.encode().unwrap().len() < 64 * 1024);
    }
}
