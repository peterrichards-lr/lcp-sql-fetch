use clap::{Parser, Subcommand, ValueEnum};

#[derive(Parser)]
#[command(name = "lcp-sql-fetch", version)]
#[command(about = "Execute local SQL scripts on Liferay Cloud and fetch results", long_about = None)]
pub struct App {
    #[command(subcommand)]
    pub command: AppCommands,

    /// Show verbose output from internal processes (lcp shell, expect, etc.)
    #[arg(short, long, global = true)]
    pub verbose: bool,
}

#[derive(ValueEnum, Clone, Debug, Default)]
pub enum DatabaseType {
    #[default]
    Psql,
    Mysql,
}

/// Which of the database users Liferay Cloud gives the service's container.
#[derive(ValueEnum, Clone, Debug, PartialEq)]
pub enum ContainerCredentials {
    /// LCP_SECRET_DATABASE_READONLY_USER and its password
    Readonly,
    /// LCP_SECRET_DATABASE_USER and LCP_SECRET_DATABASE_PASSWORD
    Admin,
}

#[derive(Subcommand)]
pub enum AppCommands {
    /// Executes a local SQL script on a Liferay Cloud database and downloads the result.
    Fetch {
        /// Project ID or full ID (e.g., 'acme' or 'acme-prd').
        #[arg(short, long)]
        project: String,

        /// Optional environment suffix (e.g., 'prd', 'uat').
        #[arg(short, long)]
        environment: Option<String>,

        /// Liferay Cloud service name (default: liferay).
        #[arg(short, long, default_value = "liferay")]
        service: String,

        /// Path to the local .sql script to execute.
        #[arg(short, long)]
        file: std::path::PathBuf,

        /// Local path for the result file.
        #[arg(short = 'o', long, default_value = "output.txt")]
        output: std::path::PathBuf,

        /// Database username. Defaults to the project-environment ID (read-only user).
        #[arg(short = 'u', long, conflicts_with = "container_credentials")]
        user: Option<String>,

        /// Database password. If missing, the tool will check the LCP_DB_PASSWORD environment variable or prompt securely.
        #[arg(
            short = 'P',
            long,
            env = "LCP_DB_PASSWORD",
            conflicts_with = "container_credentials"
        )]
        password: Option<String>,

        /// Use the database credentials Liferay Cloud already gives the
        /// container instead of a user and password: read-only by default,
        /// or `admin` for the full user. Nothing is prompted for, passed or
        /// echoed; the variables are expanded inside the container.
        #[arg(long, value_enum, num_args = 0..=1, default_missing_value = "readonly")]
        container_credentials: Option<ContainerCredentials>,

        /// Bypass the safety warning for destructive SQL statements (UPDATE, DELETE, etc.).
        #[arg(long)]
        force: bool,

        /// Database type to use for execution.
        #[arg(short = 'd', long, value_enum, default_value_t = DatabaseType::Psql)]
        database_type: DatabaseType,
    },
}
