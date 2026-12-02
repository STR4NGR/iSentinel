mod commands;
mod guard;

use anyhow::Context;
use teloxide::prelude::*;
use crate::config::Config;
use commands::Command;

pub async fn start(cfg: Config) -> anyhow::Result<()> {
    let bot = Bot::new(cfg.telegram_config().token.clone());
    let admin_id = i64::try_from(cfg.telegram_config().admin_id)
        .context("admin_id is too large")?;

    let _ = bot.send_message(ChatId(admin_id), "[iSentinel] is started!")
        .await
        .context("Failed to send admin notification")?;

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