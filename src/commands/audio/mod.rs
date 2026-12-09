mod chapter;
mod export;
mod game;
mod npc;
mod schema;
mod sfx;

use super::Context;
use crate::args::{AudioAction, GameAction};
use anyhow::Result;

pub(crate) async fn run_game_action(context: &Context, action: GameAction) -> Result<()> {
    game::run(context, action).await
}

pub(super) async fn run(context: &Context, action: AudioAction) -> Result<()> {
    match action {
        AudioAction::Schema { command } => schema::run_schema(context, command).await,
        AudioAction::Validate { file, kind } => schema::validate(context, &file, &kind).await,
        AudioAction::Sync { file } => game::run(context, GameAction::Sync { file }).await,
        AudioAction::Generate {
            game: g,
            scope,
            chapter,
            only_missing,
            voice_engine,
            sfx_engine,
        } => {
            game::run(
                context,
                GameAction::Generate {
                    game: g,
                    scope,
                    chapter,
                    only_missing,
                    voice_engine,
                    sfx_engine,
                },
            )
            .await
        }
        AudioAction::Cancel {
            game: g,
            scope,
            chapter,
        } => {
            game::run(
                context,
                GameAction::Cancel {
                    game: g,
                    scope,
                    chapter,
                },
            )
            .await
        }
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
