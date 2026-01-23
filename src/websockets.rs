use axum::{Router, extract::FromRequestParts};
use socketioxide::{SocketIo, extract::{Data, SocketRef, State}};

use crate::{common::UserCommon, state::ArcState};
use crate::models::{JoinData, PublicUserResponse, Room, Tierlist};
use crate::utils::{auth::generate_random_user, extractors::AuthenticatedUser};

pub fn init(state: ArcState) -> Router<ArcState> {

    let (layer, io) = SocketIo::builder()
        .with_state(state)
        .build_layer();

    io.ns("/", on_connect);

    Router::new()
        .layer(layer)
}

async fn on_connect(
    socket: SocketRef,
) {
    socket.on("join", join);
}

async fn join(
    socket: SocketRef,
    state: State<ArcState>,
    Data(payload): Data<JoinData>,
) {
    let tierlist_id = payload.tierlist_id.to_string();
    let user = authenticate(&socket, &state)
        .await;

    let _room = join_room(
        &state,
        &tierlist_id
    )
        .await;

    socket.leave_all();
    socket.join(tierlist_id);
    socket.emit("join", &user).ok();
    socket.broadcast().emit("user-joined", &user)
        .await.ok();
}

async fn authenticate(
    socket: &SocketRef,
    state: &ArcState,
) -> PublicUserResponse {
    let mut parts = socket.req_parts().to_owned();

    let result = AuthenticatedUser::from_request_parts(&mut parts, &state)
        .await;

    let result = match result {
        Ok(AuthenticatedUser(id)) => {
            state
                .database()
                .get_user_by_id(id)
                .await
        },
        Err(e) => Err(e),
    };

    result.unwrap_or_else(|_| generate_random_user())
        .into()
}

async fn join_room (
    state: &ArcState,
    tierlist_id: &str,
) -> Room {
    let room = state
        .rooms()
        .read()
        .await
        .get(tierlist_id)
        .cloned();

    match room {
        Some(r) => r,
        None => {
            let tierlist = Tierlist::default();
            let room = Room::new(tierlist);

            state
                .rooms()
                .write()
                .await
                .insert(tierlist_id.to_owned(), room.clone());

            room
        },
    }
}