use spacetimedb::{Identity, ReducerContext, Table, Timestamp};
use std::result::Result::{Err, Ok};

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
