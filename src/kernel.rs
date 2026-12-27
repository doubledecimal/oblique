//! Starts the Python kernel and exchanges messages with it

use std::io::{self, BufRead, BufReader, Write};
use std::process::{ChildStdin, ChildStdout, Command, Stdio};

use serde_json::{Value, json};

const KERNEL_SCRIPT: &str = include_str!("kernel.py");

pub struct Kernel {
    input: ChildStdin,
    output: BufReader<ChildStdout>,
}

impl Kernel {
    pub fn start() -> io::Result<Self> {
        let mut process = Command::new("python3")
            .arg("-c")
            .arg(KERNEL_SCRIPT)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()?;
        let input = process.stdin.take().expect("stdin is piped");
        let output = process.stdout.take().expect("stdout is piped");
        Ok(Self {
            input,
            output: BufReader::new(output),
        })
    }

    pub fn run(&mut self, code: &str) -> io::Result<String> {
        let request = json!({ "code": code });
        writeln!(self.input, "{request}")?;

        let mut line = String::new();
        let bytes_read = self.output.read_line(&mut line)?;
        if bytes_read == 0 {
            return Err(io::Error::other("the kernel has ended"));
        }

        let reply: Value = serde_json::from_str(&line)?;
        let text = reply["output"].as_str().unwrap_or_default();
        Ok(text.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn remembers_variable_between_runs() {
        let mut kernel = Kernel::start().unwrap();
        assert_eq!(kernel.run("x = 5").unwrap(), "");
        assert_eq!(kernel.run("print(x)").unwrap(), "5\n");
    }

    #[test]
    fn survives_an_error_in_the_code() {
        let mut kernel = Kernel::start().unwrap();
        let output = kernel.run("1 / 0").unwrap();
        assert!(output.contains("ZeroDivisionError"));
        assert_eq!(kernel.run("print('still here')").unwrap(), "still here\n");
    }

    #[test]
    fn reports_a_kernel_that_has_ended() {
        let mut kernel = Kernel::start().unwrap();
        assert!(kernel.run("exit()").is_err());
    }

    #[test]
    fn shows_the_value_of_the_last_line() {
        let mut kernel = Kernel::start().unwrap();
        assert_eq!(kernel.run("40 + 2").unwrap(), "42\n");
        assert_eq!(kernel.run("x = 5\nx * 2").unwrap(), "10\n");
        assert_eq!(kernel.run("print('hi')").unwrap(), "hi\n");
        assert_eq!(kernel.run("x = 5").unwrap(), "");
    }

    #[test]
    fn errors_show_only_the_users_code() {
        let mut kernel = Kernel::start().unwrap();
        for code in ["1 / 0", "1 +"] {
            let output = kernel.run(code).unwrap();
            assert!(output.contains("<cell>"), "{output}");
            assert!(!output.contains("<string>"), "{output}");
        }
    }
}
