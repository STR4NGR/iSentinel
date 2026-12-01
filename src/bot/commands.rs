use teloxide::{ prelude::*, utils::command::BotCommands };
use crate::{ config::Config, bot::guard };

#[derive(BotCommands, Clone)]
#[command(rename_rule = "lowercase", description = "veil commands:")]
pub enum Command {
    #[command(description = "show this help text", rename = "?")]
    Help,
    #[command(description = "deploy outbound_vps", rename = "deployoutbound")]
    DeployOutboundVps
}

pub async fn handle(
    bot: Bot,
    msg: Message,
    cmd: Command,
    cfg: Config,
) -> ResponseResult<()> {
    if !guard::is_admin(&msg, &cfg) {
        bot.send_message(msg.chat.id, "⛔ unauthorized").await?;
        return Ok(());
    }

    match cmd {
        Command::Help => {
            bot.send_message(msg.chat.id,
                             "/info provider_name - get provider info\n\
                                   /setdns 1.2.3.4 - set 1.2.3.4 to cloudflare dns\n\
                                   /deployinbound - deploy inbound VPS\n\
                                   /deployoutbound - deploy outbound VPS\n\
                                   /inboundstatus - get inbound VPS status").await?;
        }

        Command::DeployOutboundVps => {
            bot.send_message(msg.chat.id, "🚧 /deployoutbound VPS - TODO: not wired yet").await?;
        }

    }

    Ok(())
}
