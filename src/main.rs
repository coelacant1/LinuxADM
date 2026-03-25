mod config;
mod ldap;
mod models;
mod operations;
mod gui;

use clap::{Parser, Subcommand};
use config::{AppConfig, ServerConfig, ServerType};
use std::path::PathBuf;
use tracing::{info, error};
use tracing_subscriber;

#[derive(Parser)]
#[command(name = "linuxadm")]
#[command(about = "LDAP/Active Directory management tool", long_about = None)]
struct Cli {
    #[arg(short, long, value_name = "FILE")]
    config: Option<PathBuf>,

    #[command(subcommand)]
    command: Option<Commands>,
}

#[derive(Subcommand)]
enum Commands {
    /// Add a new LDAP/AD server configuration
    AddServer {
        /// Server name
        #[arg(short, long)]
        name: String,

        /// Server type (ad or ldap)
        #[arg(short = 't', long)]
        server_type: String,

        /// Server hostname or IP
        #[arg(short = 'h', long)]
        host: String,

        /// Server port (default: 389 for LDAP, 636 for LDAPS)
        #[arg(short, long)]
        port: Option<u16>,

        /// Base DN (e.g., DC=example,DC=com)
        #[arg(short, long)]
        base_dn: String,

        /// Use TLS
        #[arg(long)]
        tls: bool,

        /// Use STARTTLS
        #[arg(long)]
        starttls: bool,
    },

    /// List configured servers
    ListServers,

    /// Remove a server configuration
    RemoveServer {
        /// Server name to remove
        name: String,
    },

    /// Connect to a server and start interactive mode
    Connect {
        /// Server name (from configuration)
        #[arg(short, long)]
        server: String,

        /// Username for authentication
        #[arg(short, long)]
        username: String,
    },

    /// Test LDAP connection with different configurations
    TestConnection {
        /// Server hostname or IP
        #[arg(short = 'H', long)]
        host: String,

        /// Username for authentication
        #[arg(short, long)]
        username: String,

        /// Base DN (e.g., DC=example,DC=com)
        #[arg(short, long)]
        base_dn: String,
    },

    /// Start the GUI (Graphical User Interface)
    Gui {
        /// Server name (from configuration)
        #[arg(short, long)]
        server: Option<String>,
    },

    /// Search for objects
    Search {
        /// Server name
        #[arg(short, long)]
        server: String,

        /// Username for authentication
        #[arg(short, long)]
        username: String,

        /// Object type (user, group, computer, ou)
        #[arg(short = 't', long)]
        object_type: String,

        /// Search filter
        #[arg(short, long)]
        filter: Option<String>,
    },
}

fn main() -> anyhow::Result<()> {
    // Initialize tracing
    tracing_subscriber::fmt::init();

    let cli = Cli::parse();

    let config_path = cli.config.clone().unwrap_or_else(|| {
        let mut path = dirs::config_dir().unwrap_or_else(|| PathBuf::from("."));
        path.push("linuxadm");
        path.push("config.toml");
        path
    });

    // Handle GUI and TestConnection synchronously (no tokio)
    match &cli.command {
        Some(Commands::Gui { server }) => {
            info!("Starting GUI mode...");
            let config = AppConfig::load(&config_path)?;
            return gui::run_gui_sync(config, server.clone());
        }
        
        Some(Commands::TestConnection { host, username, base_dn }) => {
            use rpassword::read_password;
            use std::io::Write;
            
            print!("Password: ");
            std::io::stdout().flush()?;
            let password = read_password()?;
            
            println!("\n🔍 Testing LDAP connection to {}...\n", host);
            println!("Username: {}", username);
            println!("Base DN: {}", base_dn);
            println!("\n{}", "=".repeat(60));
            
            let results = ldap::LdapConnection::test_connection(&host, &username, &password, &base_dn);
            
            for (desc, result) in results {
                match result {
                    Ok(_) => {
                        println!("{} - SUCCESS!", desc);
                    }
                    Err(e) => {
                        println!("{} - Failed: {}", desc, e);
                    }
                }
            }
            
            println!("{}", "=".repeat(60));
            println!("\n💡 Use the configuration that shows SUCCESS when adding your server.");
            
            return Ok(());
        }
        
        _ => {
            // All other commands use tokio
            return tokio_main(cli, config_path);
        }
    }
}

#[tokio::main]
async fn tokio_main(cli: Cli, config_path: PathBuf) -> anyhow::Result<()> {
    let mut app_config = AppConfig::load(&config_path)?;

    match cli.command {
        Some(Commands::AddServer {
            name,
            server_type,
            host,
            port,
            base_dn,
            tls,
            starttls,
        }) => {
            let server_type = match server_type.to_lowercase().as_str() {
                "ad" | "activedirectory" => ServerType::ActiveDirectory,
                "ldap" => ServerType::GenericLDAP,
                _ => {
                    error!("Invalid server type. Use 'ad' or 'ldap'");
                    return Ok(());
                }
            };

            let port = port.unwrap_or(if tls { 636 } else { 389 });

            let server = ServerConfig {
                name: name.clone(),
                server_type,
                host,
                port,
                base_dn,
                use_tls: tls,
                use_starttls: starttls,
                bind_dn: None,
                verify_cert: true,
            };

            app_config.servers.push(server);
            app_config.save(&config_path)?;
            info!("Server '{}' added successfully", name);
        }

        Some(Commands::ListServers) => {
            if app_config.servers.is_empty() {
                println!("No servers configured");
            } else {
                println!("Configured servers:");
                for server in &app_config.servers {
                    println!("  {} ({:?})", server.name, server.server_type);
                    println!("    Host: {}:{}", server.host, server.port);
                    println!("    Base DN: {}", server.base_dn);
                    println!("    TLS: {}, STARTTLS: {}", server.use_tls, server.use_starttls);
                    println!();
                }
            }
        }

        Some(Commands::RemoveServer { name }) => {
            let original_len = app_config.servers.len();
            app_config.servers.retain(|s| s.name != name);

            if app_config.servers.len() < original_len {
                app_config.save(&config_path)?;
                info!("Server '{}' removed successfully", name);
            } else {
                error!("Server '{}' not found", name);
            }
        }

        Some(Commands::Connect { server, username }) => {
            let server_config = app_config
                .servers
                .iter()
                .find(|s| s.name == server)
                .ok_or_else(|| anyhow::anyhow!("Server '{}' not found", server))?
                .clone();

            use rpassword::read_password;
            use std::io::Write;

            print!("Password: ");
            std::io::stdout().flush()?;
            let password = read_password()?;

            info!("Connecting to {}...", server_config.name);
            let _connection = ldap::LdapConnection::connect(server_config, &username, &password).await?;
            info!("Connected successfully!");
        }

        Some(Commands::Search {
            server,
            username,
            object_type,
            filter,
        }) => {
            error!("Search command not yet implemented. Use GUI for searching.");
        }

        Some(Commands::Gui { .. }) | Some(Commands::TestConnection { .. }) => {
            // Already handled above
            unreachable!();
        }

        None => {
            println!("LinuxADM - Active Directory Users and Computers for Linux");
            println!("Run with --help for usage information");
            println!("\nQuick start:");
            println!("  1. Add a server: linuxadm add-server --name mydc --server-type ad --host dc.example.com --base-dn DC=example,DC=com");
            println!("  2. Connect via CLI: linuxadm connect --server mydc --username admin");
            println!("  3. Or use GUI: linuxadm gui --server mydc");
        }
    }

    Ok(())
}
