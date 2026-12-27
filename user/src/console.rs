use core::fmt::{self, Write};

use crate::{read, write};

const STDIN: usize = 0;
const STDOUT: usize = 1;

pub fn getchar() -> u8 {
    let mut c = [0u8; 1];
    assert_eq!(read(STDIN, &mut c), 1);
    c[0]
}

struct Stdout;

impl Write for Stdout {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        let _ = write(STDOUT, s.as_bytes());
        Ok(())
    }
}

pub fn print(args: fmt::Arguments<'_>) {
    Stdout.write_fmt(args).unwrap();
}

#[macro_export]
macro_rules! print {
    ($($arg:tt)*) => {
        $crate::console::print(format_args!($($arg)*))
    };
}

#[macro_export]
macro_rules! println {
    () => { $crate::print!("\n") };
    ($fmt:expr $(, $($arg:tt)*)?) => {
        $crate::print!(concat!($fmt, "\n") $(, $($arg)*)?)
    };
}
