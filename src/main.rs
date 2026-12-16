mod commands;
mod db;
use std::env;

use crate::{commands::*, db::Data};
use poise::serenity_prelude as serenity;
use ::serenity::model::id::GuildId;

#[tokio::main]
async fn main() {
    let token = std::env::var("DISCORD_TOKEN").expect("missing DISCORD_TOKEN");
    let intents = serenity::GatewayIntents::non_privileged();
    let connection_string = env::var("DATABASE_URL").expect("missing DATABASE_URL");
  
    let framework = poise::Framework::builder()
        .options(poise::FrameworkOptions {
            commands: vec![age(), get_user_by_ckey(), get_ckey_by_username(), get_ckey_by_token() ],
            ..Default::default()
        })
        .setup(|ctx, _ready, framework| {
            Box::pin(async move {
                poise::builtins::register_in_guild(ctx, &framework.options().commands, GuildId::new(1581820213593374742)).await?;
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