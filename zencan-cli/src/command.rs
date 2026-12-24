use clap::{Args, Parser, Subcommand, ValueEnum};
use clap_num::maybe_hex;
use std::{path::PathBuf, str::FromStr};
use zencan_client::common::protocol::LssIdentity;

#[derive(Debug, Parser)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Debug, Subcommand)]
pub enum Commands {
    /// Read an object via SDO
    Read(ReadArgs),
    /// Write an object via SDO
    Write(WriteArgs),
    /// Scan all node IDs to find configured devices
    Scan,
    /// Scan the PDO configuration from a node
    ScanPdoConfig(ScanPdoConfigArgs),
    /// Print info about nodes
    Info,
    /// Load a configuration from a file to a node
    LoadConfig(LoadConfigArgs),
    /// Send command to save persistable objects
    SaveObjects(SaveObjectsArgs),
    /// NMT commands
    Nmt(NmtArgs),
    /// LSS commands
    #[command(subcommand)]
    Lss(LssCommands),
    /// Send a SYNC packet
    Sync(SyncArgs),
}

#[derive(Debug, Args)]
pub struct ReadArgs {
    /// The ID of the node to read from
    #[clap(value_parser=maybe_hex::<u8>)]
    pub node_id: u8,
    /// The object index to read
    #[clap(value_parser=maybe_hex::<u16>)]
    pub index: u16,
    /// The sub object to read
    #[clap(value_parser=maybe_hex::<u8>)]
    pub sub: u8,
    /// How to interpret the response (optional)
    pub data_type: Option<SdoDataType>,
    /// Whether to print the response as hex
    // TODO octal option as well?
    #[arg(long)]
    pub hex: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, ValueEnum)]
pub enum SdoDataType {
    U32,
    U16,
    U8,
    I32,
    I16,
    I8,
    F32,
    Utf8,
}

#[derive(Debug, Args)]
pub struct WriteArgs {
    /// The ID of the node to read from
    #[clap(value_parser=maybe_hex::<u8>)]
    pub node_id: u8,
    /// The object index to read
    #[clap(value_parser=maybe_hex::<u16>)]
    pub index: u16,
    /// The sub object to read
    #[clap(value_parser=maybe_hex::<u8>)]
    pub sub: u8,
    /// How to interpret the value
    pub data_type: SdoDataType,
    /// The value to write
    #[arg(allow_negative_numbers = true)]
    pub value: String,
}

#[derive(Debug, Args)]
pub struct ScanPdoConfigArgs {
    #[clap(value_parser=maybe_hex::<u8>)]
    pub node_id: u8,
}

#[derive(Debug, Args)]
pub struct LoadConfigArgs {
    /// The ID of the node to load the configuration into
    #[clap(value_parser=maybe_hex::<u8>)]
    pub node_id: u8,
    /// Path to a node config TOML file
    #[arg(value_hint=clap::ValueHint::FilePath)]
    pub path: PathBuf,
}

#[derive(Debug, Args)]
pub struct SaveObjectsArgs {
    /// The ID of the node to command
    #[clap(value_parser=maybe_hex::<u8>)]
    pub node_id: u8,
}

#[derive(Debug, Args)]
pub struct SyncArgs {
    /// The optional count value (0-255). When omitted, sends a SYNC with zero data length.
    pub count: Option<u8>,
}

/// Specifies a node to apply an NMT command
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum NmtNodeArg {
    All,
    Specific(u8),
}

impl NmtNodeArg {
    pub fn raw(&self) -> u8 {
        match self {
            Self::All => 0,
            Self::Specific(id) => *id,
        }
    }
}

impl FromStr for NmtNodeArg {
    type Err = &'static str;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let id = if let Some(stripped) = s.strip_prefix("0x") {
            u8::from_str_radix(stripped, 16).ok()
        } else {
            s.parse::<u8>().ok()
        };

        match id {
            Some(num) => {
                if num == 0 {
                    Ok(Self::All)
                } else if num < 128 {
                    Ok(Self::Specific(num))
                } else {
                    Err("Node ID must be between 0 and 127")
                }
            }
            None => {
                if s == "all" {
                    Ok(Self::All)
                } else {
                    Err("Must specify a node ID between 0 and 127, or 'all' to broadcast")
                }
            }
        }
    }
}

#[derive(Debug, Args)]
pub struct NmtArgs {
    pub action: NmtAction,
    /// Specify the node ID to command. Use '0' or 'all' to broadcast to all nodes.
    pub node: NmtNodeArg,
}

#[derive(Clone, Copy, Debug, PartialEq, ValueEnum)]
pub enum NmtAction {
    ResetApp,
    ResetComms,
    Start,
    Stop,
    Preop,
}

#[derive(Args, Clone, Copy, Debug)]
#[group(multiple=true, requires_all=["vendor_id", "product_code", "revision", "serial"])]
pub struct IdentityArgs {
    #[clap(value_parser=maybe_hex::<u32>)]
    #[arg(required = false)]
    pub vendor_id: u32,
    /// The product to configure
    #[clap(value_parser=maybe_hex::<u32>)]
    #[arg(required = false)]
    pub product_code: u32,
    /// The revision to configure
    #[clap(value_parser=maybe_hex::<u32>)]
    #[arg(required = false)]
    pub revision: u32,
    /// The serial number
    #[clap(value_parser=maybe_hex::<u32>)]
    #[arg(required = false)]
    pub serial: u32,
}

impl From<IdentityArgs> for LssIdentity {
    fn from(value: IdentityArgs) -> Self {
        LssIdentity {
            vendor_id: value.vendor_id,
            product_code: value.product_code,
            revision: value.revision,
            serial: value.serial,
        }
    }
}

#[derive(Debug, Subcommand)]
pub enum LssCommands {
    /// Put the specified device into configuration mode, and put all others into waiting mode
    Activate {
        #[clap(flatten)]
        identity: IdentityArgs,
    },
    /// Perform a fastscan to find unconfigured nodes
    Fastscan {
        /// Timeout for waiting for fastscan response in milliseconds
        #[arg(default_value = "5")]
        timeout: u64,
    },
    SetNodeId {
        /// The node ID to assign
        #[clap(value_parser=maybe_hex::<u8>)]
        node_id: u8,
        #[clap(flatten)]
        identity: Option<IdentityArgs>,
    },
    StoreConfig {
        #[clap(flatten)]
        identity: Option<IdentityArgs>,
    },
    /// Globally enable or disable configuration mode
    Global {
        /// 0 to put in waiting, 1 to put into configuration
        #[clap(action=clap::ArgAction::Set)]
        enable: u8,
    },
}

#[cfg(test)]
mod tests {
    use super::{Cli, Commands, SdoDataType};
    use clap::Parser;

    #[test]
    fn test_negative_sdo_write_args() {
        let cli = Cli::try_parse_from(["zencan-cli", "write", "1", "0x2000", "1", "i32", "-4"])
            .expect("negative signed SDO write value should parse");

        match cli.command {
            Commands::Write(args) => {
                assert_eq!(args.node_id, 1);
                assert_eq!(args.index, 0x2000);
                assert_eq!(args.sub, 1);
                assert_eq!(args.data_type, SdoDataType::I32);
                assert_eq!(args.value, "-4");
            }
            other => panic!("expected write command, got {other:?}"),
        }
    }

    #[test]
    fn test_hex_node_id_args() {
        let cli = Cli::try_parse_from(["zencan-cli", "read", "0x10", "0x2000", "1"])
            .expect("hex node ID should parse");

        match cli.command {
            Commands::Read(args) => {
                assert_eq!(args.node_id, 16);
                assert_eq!(args.index, 0x2000);
                assert_eq!(args.sub, 1);
            }
            other => panic!("expected read command, got {other:?}"),
        }
    }
}
