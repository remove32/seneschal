mod commands;
mod db;
use std::{env, sync::Arc};

use crate::{commands::*, db::Data};
use poise::serenity_prelude as serenity;
use ::serenity::{all::prelude::GatewayIntents, model::id::GuildId};

#[tokio::main]
async fn main() {
    let token = env::var("DISCORD_TOKEN").expect("missing DISCORD_TOKEN");
    let intents = GatewayIntents::non_privileged() | GatewayIntents::MESSAGE_CONTENT;
    let connection_string = env::var("DATABASE_URL").expect("missing DATABASE_URL");
    let guild_id = env::var("GUILD_ID").expect("missing GUILD_ID").parse::<u64>().unwrap();    
    let framework = poise::Framework::builder()
        .options(poise::FrameworkOptions {
            prefix_options: poise::PrefixFrameworkOptions {
                prefix: Some("/".into()),
                edit_tracker: Some(Arc::new(poise::EditTracker::for_timespan(std::time::Duration::from_secs(3600)))),
                case_insensitive_commands: true,
                ..Default::default()
            },
            commands: vec![age(), get_user_by_ckey(), get_ckey_by_username(), get_ckey_by_token(), verify()],
            ..Default::default()
        })
        .setup(move |ctx, _ready, framework| {
            Box::pin(async move {
                poise::builtins::register_in_guild(ctx, &framework.options().commands, GuildId::new(guild_id)).await?;
                let db_struct = Data::init(connection_string).await;
                Ok(db_struct)
            })
        })
        .build();
        
    let client = serenity::ClientBuilder::new(token, intents)
        .framework(framework)
        .await;
    client.unwrap().start().await.unwrap(); 
}