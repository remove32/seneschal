use std::time::Duration;
use serenity::model::id::UserId;
use sqlx::types::time::OffsetDateTime;
use sqlx::{ Pool};
use sqlx::mysql::{MySql, MySqlPoolOptions};

pub struct Data {
    pub pool: Pool<MySql>    
} 
impl Data {
    pub async fn init (url: String) -> Self{
        let pool_options = MySqlPoolOptions::new()
        .min_connections(2)
        .max_connections(20)
        .acquire_timeout(Duration::from_mins(3))
        .max_lifetime(Duration::from_hours(1));    
        let pool = pool_options.connect(url.as_str()).await.unwrap();
        Self { pool }
    }
}

#[allow(dead_code)] //not actually dead, I just am not constructing it by hand
pub struct DiscordLink {
    pub discord_id: Option<i64>,
    pub ckey: Option<String>,
    pub timestamp: Option<OffsetDateTime>,
    pub one_time_token: Option<String>
}
impl DiscordLink{
    const EMPTY: DiscordLink = DiscordLink {
        discord_id : None,
        ckey: None,
        timestamp: None,
        one_time_token: None
    };
}


pub async fn get_link_by_ckey (connection: &Pool<MySql>, ckey: String) -> DiscordLink{
    return sqlx::query_as!(DiscordLink,
        "SELECT discord_id, ckey, timestamp, one_time_token FROM test.discord_links WHERE ckey = ? GROUP BY ckey, discord_id, one_time_token ORDER BY timestamp desc LIMIT 1", ckey)
        .fetch_one(connection)
        .await.unwrap_or(  DiscordLink::EMPTY);
}

pub async fn get_link_by_token (connection: &Pool<MySql>, token: String) -> DiscordLink{
    return sqlx::query_as!(DiscordLink,
        "SELECT discord_id, ckey, timestamp, one_time_token FROM test.discord_links WHERE one_time_token = ? GROUP BY ckey, discord_id, one_time_token ORDER BY timestamp desc LIMIT 1", token)
        .fetch_one(connection)
        .await.unwrap_or(  DiscordLink::EMPTY);
}

pub async fn get_link_by_discord_id (connection: &Pool<MySql>, discord_id: UserId) -> DiscordLink{
    return sqlx::query_as!(DiscordLink,
        "SELECT discord_id, ckey, timestamp, one_time_token FROM test.discord_links WHERE discord_id = ? GROUP BY ckey, discord_id, one_time_token ORDER BY timestamp desc LIMIT 1", &discord_id.to_string())
        .fetch_one(connection)
        .await.unwrap_or(  DiscordLink::EMPTY);
}

pub async fn update_link_with_discord_id (connection: &Pool<MySql>, discord_id: UserId, token: String) -> bool {
    let x = sqlx::query(
        "update test.discord_links set discord_id = ? where one_time_token = ?"
    ).bind(&discord_id.to_string()).bind(token).execute(connection).await;   
    if x.unwrap().rows_affected() == 1 {
        return true;
    }
    return false;
}