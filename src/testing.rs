use laravel::Application;
use laravel::foundation::ApplicationBuilder;

/// The application under test: a rolled-back copy of the database that holds the seeded products.
pub fn create() -> Application {
    configure().create()
}

pub fn configure() -> ApplicationBuilder {
    crate::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_envs([
            ("APP_ENV", "testing"),
            ("APP_DEBUG", "true"),
            ("BCRYPT_ROUNDS", "4"),
            ("CACHE_STORE", "memory"),
            ("MAIL_MAILER", "log"),
            ("QUEUE_CONNECTION", "sync"),
            ("SESSION_DRIVER", "memory"),
            ("AI_EMBEDDINGS_PROVIDER", "ollama"),
            ("OLLAMA_EMBEDDING_MODEL", "nomic-embed-text"),
        ])
        .refresh_database()
        .seed_once(crate::seeders::products)
}
