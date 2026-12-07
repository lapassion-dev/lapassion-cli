mod chapter;
mod export;
mod game;
mod npc;
mod schema;
mod sfx;

use super::Context;
use crate::args::AudioAction;
use anyhow::Result;

pub(super) async fn run(context: &Context, action: AudioAction) -> Result<()> {
    match action {
        AudioAction::Schema { command } => schema::run_schema(context, command).await,
        AudioAction::Validate { file, kind } => schema::validate(context, &file, &kind).await,
        AudioAction::Game { command } => game::run(context, command).await,
        AudioAction::Chapter { command } => chapter::run(context, command).await,
        AudioAction::Npc { command } => npc::run(context, command).await,
        AudioAction::Sfx { command } => sfx::run(context, command).await,
        AudioAction::Export {
            game,
            format,
            sample_rate,
            channels,
            no_portraits,
            out,
        } => {
            export::run(
                context,
                &game,
                &format,
                sample_rate,
                &channels,
                !no_portraits,
                &out,
            )
            .await
        }
    }
}
