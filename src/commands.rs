use poise::serenity_prelude as serenity;
use crate::db::{Data, get_link_by_ckey, get_link_by_discord_id, get_link_by_token};


type Error = Box<dyn std::error::Error + Send + Sync>;
type Context<'a> = poise::Context<'a, Data, Error>;

/// Displays your or another user's account creation date
#[poise::command(slash_command, prefix_command)]
pub(crate) async fn age(
    ctx: Context<'_>,
    #[description = "Selected user"] user: Option<serenity::User>,
) -> Result<(), Error> {
    let u = user.as_ref().unwrap_or_else(|| ctx.author());
    let response = format!("{}'s account was created at {}", u.name, u.created_at());
    ctx.say(response).await?;
    Ok(())
}


/// Get discord ID for a given ckey, if any
#[poise::command(slash_command, prefix_command)]
pub(crate) async fn get_user_by_ckey(
    ctx: Context<'_>,
    #[description = "ckey"] ckey: String,
) -> Result<(), Error> {
    
    let pool = &ctx.data().pool;
    let id = get_link_by_ckey(pool, ckey).await.discord_id;
    let response = match id {
        Some(i) => format!("gotcha bitch {i}"),
        None => format!("no matching user")
    };

    ctx.say(response).await?;
    Ok(())
}

/// Get discord ID for a given ckey, if any
#[poise::command(slash_command, prefix_command)]
pub(crate) async fn get_ckey_by_username(
    ctx: Context<'_>,
    #[description = "Selected user"] user: Option<serenity::User>,
) -> Result<(), Error> {
    let u = user.as_ref().unwrap_or_else(|| ctx.author());
    let pool = &ctx.data().pool;
    let id = get_link_by_discord_id(pool, u.id).await.ckey;
    let mut response = String::from("no user found");
    if !id.is_empty() {
        response = format!("found user {id}");
    }

    ctx.say(response).await?;
    Ok(())
}

/// Get discord ID for a given ckey, if any
#[poise::command(slash_command, prefix_command)]
pub(crate) async fn get_ckey_by_token(
    ctx: Context<'_>,
    #[description = "One Time Token"] token: String,
) -> Result<(), Error> {
    let pool = &ctx.data().pool;
    let id = get_link_by_token(pool, token).await.ckey;
    let mut response = String::from("no user found");
    if !id.is_empty() {
        response = format!("found user {id}");
    }

    ctx.say(response).await?;
    Ok(())
}