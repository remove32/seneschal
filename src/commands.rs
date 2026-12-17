use poise::{ serenity_prelude as serenity};
use crate::db::{Data, get_link_by_ckey, get_link_by_discord_id, get_link_by_token, update_link_with_discord_id};

type Error = Box<dyn std::error::Error + Send + Sync>;
type Context<'a> = poise::Context<'a, Data, Error>;

async fn reply_ephemeral(ctx: Context<'_>, message: String){
    let reply = {poise::CreateReply::default()
        .content(message).ephemeral(true)};
    let _ = ctx.send(reply).await;
}



/// Displays your or another user's account creation date
#[poise::command(slash_command, prefix_command)]
pub(crate) async fn age(
    ctx: Context<'_>,
    #[description = "Selected user"] user: Option<serenity::User>,
) -> Result<(), Error> {
    let u = user.as_ref().unwrap_or_else(|| ctx.author());
    let response = format!("{}'s account was created at {}", u.name, u.created_at());
    reply_ephemeral(ctx,response).await;
    Ok(())
}

fn validate_token(token: &String) -> bool{
    return token.len() > 20 && token.len() < 100 && token.split("-").count() == 6;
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

    reply_ephemeral(ctx,response).await;
    Ok(())
}

/// Get discord ID for a given ckey, if any
#[poise::command(slash_command, prefix_command, context_menu_command = "Get ckey")]
pub(crate) async fn get_ckey_by_username(
    ctx: Context<'_>,
    #[description = "Selected user"] user: serenity::User,
) -> Result<(), Error> {
    let pool = &ctx.data().pool;
    let id = get_link_by_discord_id(pool, user.id).await.ckey;
    let mut response = String::from("no user found");
    if id.is_some() {
        let id = id.unwrap();
        response = format!("found user {id}");
    }

    reply_ephemeral(ctx,response).await;
    Ok(())
}

/// Get discord ID for a given ckey, if any
#[poise::command(slash_command, prefix_command)]
pub(crate) async fn get_ckey_by_token(
    ctx: Context<'_>,
    #[description = "One Time Token"] token: String,
) -> Result<(), Error> {
    let pool = &ctx.data().pool;
    if !validate_token(&token){
        reply_ephemeral(ctx,format!("That doesn't look like a valid token!")).await;
        return Ok(());
    }

    let id = get_link_by_token(pool, token).await.ckey;
    let mut response = String::from("no user found");
    if id.is_some() {
        let id = id.unwrap();
        response = format!("found user {id}");
    }

    reply_ephemeral(ctx,response).await;
    Ok(())
}

/// Get discord ID for a given ckey, if any
#[poise::command(slash_command, prefix_command)]
pub(crate) async fn verify(
    ctx: Context<'_>,
    #[description = "One Time Token"] token: String,
) -> Result<(), Error> {
    let pool = &ctx.data().pool;
    let u = ctx.author();
    let check = get_link_by_discord_id(pool, u.id).await;
    if check.ckey.is_some(){
        reply_ephemeral(ctx,format!("You already have a linked account! Contact an admin if this is wrong!")).await;
        return Ok(());
    }
    if !validate_token(&token){
        reply_ephemeral(ctx,format!("That doesn't look like a valid token!")).await;
        return Ok(());
    }
    let doublecheck = get_link_by_token(pool, token.clone()).await.discord_id;
    if doublecheck.is_some() {
        let id = doublecheck.unwrap();
        reply_ephemeral(ctx, format!("That token is already linked to {id}! Please request a new one in game!")).await;
        return Ok(());
    }

    let updated = update_link_with_discord_id(pool, u.id, token.clone()).await;
    if updated{
        let httpcache = ctx.http();
        let guild_id = ctx.guild_id().unwrap();
        let roles = httpcache.get_guild_roles(guild_id).await?;
        let verified_role = roles.iter().find(|&x| x.name.eq_ignore_ascii_case("verified") ).unwrap().id;

        if !u.has_role(httpcache, guild_id, verified_role).await?{
            httpcache.add_member_role(guild_id, u.id, verified_role, Some("verified via command")).await?;
        }        
        ctx.reply("Verified!").await?;
        return Ok(());
    }
    
    panic!("unexpected error in verification")
}