use {
    crate::*,
    std::{
        path::PathBuf,
    },
};

/// A printer writing lines as a CSV file
struct CsvPrinter {
    parse_opts: LogLineParseOptions,
}

impl CsvPrinter {
    pub fn new(opts: LogLineParseOptions) -> Self {
        Self { parse_opts: opts }
    }
}

impl LineConsumer for CsvPrinter {
    fn start_eating(
        &mut self,
        _first_date: Date,
    ) {
        println!("date,time,remote address,method,path,status,bytes sent,referer,user agent");
    }

    fn eat_line(
        &mut self,
        line: LogLine,
        _raw_line: &str,
        filtered_out: bool,
    ) {
        if filtered_out { return; }
        println!(
            r#"{},{},{},{},"{}",{},{},"{}","{}""#,
            line.date(),
            line.time(),
            line.remote_addr,
            line.method,
            line.path,
            line.status,
            line.bytes_sent,
            line.referer,
            line.user_agent,
        );
    }

    fn log_line_parse_options(&self) -> LogLineParseOptions {
        self.parse_opts
    }
}

pub fn print_csv_lines(
    path: &[PathBuf],
    args: &args::Args,
) -> Result<(), RhitError> {
    let parse_opts = LogLineParseOptions::from_fields(args.fields.as_ref());
    let mut printer = CsvPrinter::new(parse_opts);
    let mut file_reader = FileReader::new(path, args, &mut printer)?;
    time!("reading files", file_reader.read_all_files())?;
    Ok(())
}
