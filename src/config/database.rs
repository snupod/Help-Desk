use laravel::config::database::{ConnectionConfig, Database};
use laravel::config::{self, Env};

#[config::section]
fn database(env: &Env) -> Database {
    let mut database = Database::from_env(env);

    database
        .add_connection(
            "mariadb",
            ConnectionConfig::new("mariadb://root:rootpassword@127.0.0.1:3306/app_db"),
        )
        .apply_env(env);

    database
}
