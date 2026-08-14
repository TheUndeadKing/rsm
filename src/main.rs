mod security;
mod replace;
mod get;
mod print_column;
mod print_row;

use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "rsm")]
#[command(about = "Rust String Manipulation - A human-friendly text processing tool", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Replace text in a file
    Replace {
        /// Text to search for
        #[arg(short = 'f', long)]
        from: String,

        /// Replacement text
        #[arg(short = 't', long)]
        to: String,

        /// Input file (omit for stdin)
        file: Option<String>,

        /// Output file (default: modify in-place or stdout for stdin)
        #[arg(short, long)]
        output: Option<String>,

        /// Case-insensitive matching
        #[arg(short, long)]
        insensitive: bool,
    },

    /// Find lines containing a pattern
    Get {
        /// Pattern to search for
        pattern: String,

        /// Input file (omit for stdin)
        file: Option<String>,

        /// Case-insensitive matching
        #[arg(short, long)]
        insensitive: bool,

        /// Show count instead of lines
        #[arg(short, long)]
        count: bool,
    },

    /// Print operations (column or row)
    Print {
        #[command(subcommand)]
        operation: PrintOperation,
    },
}

#[derive(Subcommand)]
enum PrintOperation {
    /// Print column(s) from a file
    Column {
        /// Column selector (e.g., 2, 1,3, or 2-4)
        selector: String,

        /// Input file (omit for stdin)
        file: Option<String>,

        /// Input column delimiter
        #[arg(short, long)]
        delimiter: String,

        /// Output column delimiter (default: space)
        #[arg(short, long, default_value = " ")]
        output: String,
    },

    /// Print row(s) from a file
    Row {
        /// Input file
        file: String,

        /// Count total lines
        #[arg(short, long)]
        count: bool,

        /// Include empty lines in count
        #[arg(long)]
        no_skip_empty: bool,

        /// Print first N lines
        #[arg(short = 'f', long)]
        first: Option<usize>,

        /// Print last N lines
        #[arg(short, long)]
        last: Option<usize>,

        /// Print specific line number
        #[arg(short = 'n', long)]
        line: Option<usize>,

        /// Print line ranges (e.g., 1-5,10-15)
        #[arg(short, long)]
        range: Option<String>,
    },
}

fn main() {
    let cli = Cli::parse();

    let result = match cli.command {
        Commands::Replace {
            from,
            to,
            file,
            output,
            insensitive,
        } => replace::replace(
            &from,
            &to,
            file.as_deref(),
            output.as_deref(),
            insensitive,
        ),

        Commands::Get {
            pattern,
            file,
            insensitive,
            count,
        } => get::get(&pattern, file.as_deref(), insensitive, count),

        Commands::Print { operation } => match operation {
            PrintOperation::Column {
                selector,
                file,
                delimiter,
                output,
            } => print_column::print_column(&selector, file.as_deref(), &delimiter, &output),

            PrintOperation::Row {
                file,
                count,
                no_skip_empty,
                first,
                last,
                line,
                range,
            } => print_row::print_row(
                &file,
                count,
                no_skip_empty,
                first,
                last,
                line,
                range.as_deref(),
            ),
        },
    };

    if let Err(e) = result {
        eprintln!("{}", e);
        std::process::exit(1);
    }
}
