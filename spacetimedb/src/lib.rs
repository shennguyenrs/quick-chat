use spacetimedb::{Identity, ReducerContext, Table, Timestamp};
use std::result::Result::{Err, Ok};

#[spacetimedb::table(accessor = adjective_seed, public)]
pub struct AdjectiveSeed {
    #[primary_key]
    #[auto_inc]
    id: i64,
    name: String,
}

#[spacetimedb::table(accessor = noun_seed, public)]
pub struct NounSeed {
    #[primary_key]
    #[auto_inc]
    id: i64,
    name: String,
}

#[spacetimedb::table(accessor = person, public)]
pub struct Person {
    #[primary_key]
    identity: Identity,
    name: String,
    online: bool,
}

#[spacetimedb::table(accessor = message, public)]
pub struct Message {
    sender: Identity,
    content: String,
    timestamp: Timestamp,
}

#[spacetimedb::reducer(init)]
pub fn init(_ctx: &ReducerContext) {
    // Called when the module is initially published
}

#[spacetimedb::reducer(client_connected)]
pub fn client_connected(ctx: &ReducerContext) -> Result<(), String> {
    // Called everytime a new client connects
    if let Some(user) = ctx.db.person().identity().find(ctx.sender()) {
        ctx.db.person().identity().update(Person {
            online: true,
            ..user
        });
        Ok(())
    } else {
        log::info!("New user connected {:?}", ctx.sender());
        Ok(())
    }
}

#[spacetimedb::reducer(client_disconnected)]
pub fn client_disconnected(ctx: &ReducerContext) -> Result<(), String> {
    // Called everytime a client disconnects
    if let Some(_user) = ctx.db.person().identity().find(ctx.sender()) {
        ctx.db.person().identity().delete(ctx.sender());
        Ok(())
    } else {
        log::info!("Anonymous user disconnected {:?}", ctx.sender());
        Ok(())
    }
}

#[spacetimedb::reducer]
pub fn add_user(ctx: &ReducerContext, name: String) -> Result<(), String> {
    let name = if name.is_empty() {
        Err("Name must not empty".to_string())
    } else {
        Ok(name)
    };

    if let Some(_user) = ctx.db.person().identity().find(ctx.sender()) {
        Err("User name exists".to_string())
    } else {
        ctx.db.person().insert(Person {
            identity: ctx.sender(),
            name: name?,
            online: false,
        });
        Ok(())
    }
}

#[spacetimedb::reducer]
pub fn send_message(ctx: &ReducerContext, message: String) -> Result<(), String> {
    let message = if message.is_empty() {
        Err("Message must not empty".to_string())
    } else {
        Ok(message)
    };

    ctx.db.message().insert(Message {
        sender: ctx.sender(),
        content: message?,
        timestamp: ctx.timestamp,
    });
    Ok(())
}

#[spacetimedb::reducer]
pub fn say_hello(ctx: &ReducerContext) {
    for person in ctx.db.person().iter() {
        log::info!("Hello, {}!", person.name);
    }
    log::info!("Hello, World!");
}

pub fn generate_meeting_code(ctx: &ReducerContext) -> String {
    let timestamp = ctx
        .timestamp
        .to_duration_since_unix_epoch()
        .map(|d| d.as_micros() as u64)
        .unwrap_or_else(|d| d.as_micros() as u64);

    let noun_count = ctx.db.noun_seed().count();
    let adj_count = ctx.db.adjective_seed().count();

    let suffix = timestamp % 10000;

    if noun_count == 0 || adj_count == 0 {
        return format!("new-meeting-{}", suffix);
    }

    let random_noun_id = (timestamp % noun_count) + 1;
    let random_adj_id = ((timestamp / 7) % adj_count) + 1;

    let random_noun = ctx
        .db
        .noun_seed()
        .id()
        .find(random_noun_id as i64)
        .map(|s| s.name)
        .unwrap_or_else(|| "meeting".to_string());

    let random_adj = ctx
        .db
        .adjective_seed()
        .id()
        .find(random_adj_id as i64)
        .map(|s| s.name)
        .unwrap_or_else(|| "meeting".to_string());

    format!("{}-{}-{}", random_adj, random_noun, suffix)
}
