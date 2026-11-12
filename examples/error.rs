// =========================================================================
// LIBRARY LEVEL
// =========================================================================

mod my_library {
    use std::net::TcpStream;
    use vsl::error::prelude::*;

    // --- PUBLIC ERROR API ---
    #[derive(Error, Debug)]
    pub enum LibError {
        #[error("Failed to connect to the server")]
        UnableToConnect(#[source] AnyError),

        #[error("Invalid configuration: {reason}")]
        InvalidConfig { reason: String },
    }

    // --- INTERNAL SUBSYSTEM (Parser) ---
    mod parser {
        use std::fs::File;
        use std::io::{BufRead, BufReader};
        use vsl::error::prelude::*;

        #[derive(Error, Debug)]
        pub enum ParseSubsystemError {
            // With extra data payload
            #[error("Configuration file '{filename}' is completely missing")]
            FileNotFound {
                filename: String,
                #[source]
                source: AnyError,
            },

            // Without extra data payload
            #[error("The content is not a valid integer")]
            InvalidPortFormat(#[source] AnyError),
        }

        pub fn read_and_parse_port(filename: &str) -> Result<u16, ParseSubsystemError> {
            let file = File::open(filename)
                .context("Failed to open file")
                // Use `context_err` when you need to move data (filename) into a closure
                .context_err(|e| ParseSubsystemError::FileNotFound {
                    filename: filename.to_owned(),
                    source: e,
                })?;

            let mut reader = BufReader::new(file);
            let mut line = String::new();
            reader
                .read_line(&mut line)
                .context("Failed to read line bytes")
                // Shorthand `context_err` for strict tuple variant without payloads
                .context_err(ParseSubsystemError::InvalidPortFormat)?;

            let port: u16 = line
                .trim()
                .parse()
                .context("String to integer transformation failed")
                .context_err(ParseSubsystemError::InvalidPortFormat)?;

            Ok(port)
        }
    }

    #[allow(unreachable_code)]
    fn raise_any_error() -> AnyResult<()> {
        if false {
            return Err(any_err!("AnyErr ({})", "any_err!"));
        }

        if false {
            return_err!("AnyErr ({})", "return_err!");
        }

        if false {
            assert_err!(false, "AnyErr ({})", "assert_err!");
        }

        Ok(())
    }

    // --- PUBLIC API ---
    pub fn connect(filename: &str) -> Result<TcpStream, LibError> {
        raise_any_error() //
            .context_err(LibError::UnableToConnect)?;

        let port = match parser::read_and_parse_port(filename) {
            Ok(p) => p,
            Err(parser::ParseSubsystemError::FileNotFound {
                filename,
                source: _,
            }) => {
                println!("Log: Configuration missing at '{filename}'. Using fallback 8080");
                8080
            }
            Err(parser::ParseSubsystemError::InvalidPortFormat(source)) => {
                return Err(LibError::UnableToConnect(source));
            }
        };

        if port < 1024 && port != 8080 {
            return Err(LibError::InvalidConfig {
                reason: format!("Port {port} is reserved by the system"),
            });
        }

        let addr = format!("127.0.0.1:{port}");
        let stream = TcpStream::connect(addr) //
            .context_err(LibError::UnableToConnect)?;

        Ok(stream)
    }
}

// =========================================================================
// APPLICATION LEVEL
// =========================================================================

use vsl::error::prelude::*;

fn initialize_backend() -> AnyResult<()> {
    let _stream = my_library::connect("config.txt") //
        .context("FAIL")?;

    println!("Success");
    Ok(())
}

fn main() {
    if let Err(err) = initialize_backend() {
        eprintln!("\nError (Display):");
        eprintln!("------------------------------------------------------------------------------");
        eprintln!("{err}");
        eprintln!("------------------------------------------------------------------------------");

        eprintln!("\nError (Debug):");
        eprintln!("------------------------------------------------------------------------------");
        eprintln!("{err:?}");
        eprintln!("------------------------------------------------------------------------------");
    }
}
