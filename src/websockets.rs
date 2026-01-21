use axum::{Router, extract::FromRequestParts};
use socketioxide::{SocketIo, extract::{Data, SocketRef, State}};

use crate::{common::UserCommon, models::{JoinData, PublicUserResponse}, state::ArcState, utils::{auth::generate_random_user, extractors::AuthenticatedUser}};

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
    let user = authenticate(&socket, &state)
        .await;

    socket.leave_all();
    socket.join(payload.tierlist_id.to_string());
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