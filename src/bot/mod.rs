mod commands;
mod guard;

use teloxide::prelude::*;
use crate::config::Config;
use commands::Command;

pub async fn start(cfg: Config) -> anyhow::Result<()> {
    let bot = Bot::new(cfg.telegram_config().token.clone());

    let handler = Update::filter_message()
        .filter_command::<Command>()
        .endpoint(move |bot: Bot, msg: Message, cmd: Command| {
            let cfg = cfg.clone();
            async move { commands::handle(bot, msg, cmd, cfg).await }
        });

    Dispatcher::builder(bot, handler)
        .enable_ctrlc_handler()
        .build()
        .dispatch()
        .await;

    Ok(())
}