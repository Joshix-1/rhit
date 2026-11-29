use {
    crate::*,
    std::{
        path::PathBuf,
    },
};

/// A printer writing lines as a JSON array
struct JsonPrinter {
    written: usize,
    parse_options: LogLineParseOptions,
}

impl JsonPrinter {
    pub fn new(opt: LogLineParseOptions) -> Self {
        Self {
            written: 0,
            parse_options: opt,
        }
    }
}

impl LineConsumer for JsonPrinter {
    fn eat_line(
        &mut self,
        line: LogLine,
        _raw_line: &str,
        filtered_out: bool,
    ) {
        if filtered_out { return; }
        if self.written > 0 {
            println!(",");
        } else {
            println!("[");
        }
        print!(r#"  {{
    "date": "{}",
    "time": "{}",
    "remote_addr": "{}",
    "method": "{}",
    "path": "{}",
    "status": "{}",
    "bytes_sent": {},
    "referer": "{}",
    "user_agent": "{}"
  }}"#,
            line.date(),
            line.time(),
            line.remote_addr,
            line.method,
            line.path,
            line.status,
            line.bytes_sent,
            line.referer,
            line.user_agent
        );
        self.written += 1;
    }
    fn end_eating(
        &mut self,
    ) {
        if self.written == 0 {
            print!("[");
        }
        println!("\n]");
    }

    fn log_line_parse_options(&self) -> LogLineParseOptions {
        self.parse_options
    }
}

pub fn print_json_lines(
    path: &[PathBuf],
    args: &args::Args,
) -> Result<(), RhitError> {
    let parse_opts = LogLineParseOptions::from_fields(args.fields.as_ref());
    let mut printer = JsonPrinter::new(parse_opts);
    let mut file_reader = FileReader::new(path, args, &mut printer)?;
    time!("reading files", file_reader.read_all_files())?;
    Ok(())
}
