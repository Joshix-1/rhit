use crate::LogLineParseOptions;

use {
    crate::{
        Date,
        LogLine,
    },
};

pub trait LineConsumer {
    fn log_line_parse_options(&self) -> LogLineParseOptions {
        LogLineParseOptions::all()
    }

    fn start_eating(
        &mut self,
        _first_date: Date,
    ) {
    }
    fn eat_line(
        &mut self,
        log_line: LogLine,
        raw_line: &str,
        filtered_out: bool,
    );
    fn end_eating(
        &mut self,
    ) {
    }
}
