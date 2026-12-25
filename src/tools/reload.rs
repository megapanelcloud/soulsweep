//! `reload`: what `/soulsweep reload` does.

use std::sync::Arc;

use soulshale_plugin::calls::Answer;
use soulshale_plugin::data;
use soulshale_plugin::prelude::*;

use super::send;
use crate::logic::text::summary;
use crate::state::State;

/// Reads a file, so it runs in the background.
pub(super) fn start(state: &Arc<State>, who: &str, answer: Answer) -> Result<()> {
    let state = Arc::clone(state);
    soulshale_plugin::info!("{who} used reload");
    scheduler::run_async(move || {
        let told = match state.reload() {
            Ok(()) => data!({ "loaded": true }),
            // Not a refusal: all removing has stopped now.
            Err(problem) => data!({ "loaded": false, "problem": summary(&problem) }),
        };
        send(answer, Ok(told));
    })?;
    Ok(())
}
