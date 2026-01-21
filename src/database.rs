use mongodb::{Client, Database, options::{AuthMechanism, ClientOptions, Credential, ServerApi, ServerApiVersion}};

use crate::AppConfig;

pub async fn init_db(config: &AppConfig) -> Database {
    let uri = format!("mongodb://{}:{}/", config.db_host(), config.db_port());
    let mut options = ClientOptions::parse(uri)
        .await
        .unwrap();

    let credentials = Credential::builder()
        .username(config.db_user().clone())
        .password(config.db_password().clone())
        .mechanism(AuthMechanism::ScramSha256)
        .build();

    let server_api = ServerApi::builder()
        .version(ServerApiVersion::V1)
        .build();

    options.server_api = Some(server_api);
    options.credential = Some(credentials);

    let client = Client::with_options(options).unwrap();

    client.database(&config.db_name())
}

impl CollectionGetter for Database {
    fn get_collection<T: Send + Sync>(&self, collection: Collection) -> mongodb::Collection<T> {
        collection.get(self)
    }
}

pub enum Collection {
    Tierlists,
    Users,
    RefreshTokens,
}

impl Collection {
    pub fn get<T: Send + Sync>(&self, database: &Database) -> mongodb::Collection<T> {
        match self {
            Collection::Tierlists => database.collection("Tierlists"),
            Collection::Users => database.collection("Users"),
            Collection::RefreshTokens => database.collection("RefreshTokens"),
        }
    }
}

#[allow(dead_code)]
pub trait CollectionGetter {
    fn get_collection<T: Send + Sync>(&self, collection: Collection) -> mongodb::Collection<T>;
}