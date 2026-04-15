use std::{env, u16};
use std::io::{self, Read, Write, stderr, stdin, stdout};
use std::str::FromStr;
use crossterm::cursor::{MoveDown, MoveToColumn, MoveUp};
use crossterm::style::{SetAttribute, SetForegroundColor, Stylize};

use crossterm::{queue, execute, style::{Color, Print}};

enum TextAlign {
    Left,
    Center
}

enum Argument<T> {
    None,
    Auto,
    Some(T)
}

impl<T> FromStr for Argument<T>
where
    T: FromStr,
{
    type Err = T::Err;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "auto" => Ok(Argument::Auto),
            _ => {
                let val = s.parse::<T>()?;
                Ok(Argument::Some(val))
            }
        }
    }
}

fn draw(x: u16, y: u16, width: u16, height: u16, top_height: u16, color_code: u8, text: Vec<&str>, text_align: TextAlign, clear: bool) -> io::Result<()> {
    let mut stdout = stdout();
    let color = Color::AnsiValue(color_code);
    let outer_width = width + 4;
    queue!(
        stdout,
        Print("\n".repeat(y as usize)),
        MoveToColumn(x),
        SetForegroundColor(color),
        Print("╓"),
        Print("─".repeat(outer_width as usize)),
        Print("╖\n"),
    )?;
    for _ in 0..top_height {
        queue!(
            stdout,
            MoveToColumn(x),
            Print("║"),
            MoveToColumn(x + 1 + outer_width),
            Print("║\n"),
        )?;
    }
    queue!(
        stdout,
        MoveToColumn(x),
        Print("╠"),
        Print("═".repeat(outer_width as usize)),
        Print("╣\n"),
        MoveToColumn(x),
        Print("║ ┌"),
        Print("─".repeat(width as usize)),
        Print("┐ ║\n"),
    )?;
    if clear {
        for _ in 0..height {
            queue!(
                stdout,
                MoveToColumn(x),
                Print("║ │"),
                Print(" ".repeat(width as usize)),
                Print("│ ║\n"),
            )?;
        }
    } else {
        for _ in 0..height {
            queue!(
                stdout,
                MoveToColumn(x),
                Print("║ │"),
                MoveToColumn(x + 3 + width),
                Print("│ ║\n"),
            )?;
        }
    }
    queue!(
        stdout,
        MoveToColumn(x),
        Print("║ └"),
        Print("─".repeat(width as usize)),
        Print("┘ ║\n"),
    )?;
    queue!(
        stdout,
        MoveToColumn(x),
        Print("╚"),
        Print("═".repeat(outer_width as usize)),
        Print("╝\n"),
    )?;

    let text_count = text.len() as u16;
    let vertical_pad = (height - text_count) / 2;
    let lines_to_move_up = 2 + height - vertical_pad;

    queue!(
        stdout,
        SetAttribute(crossterm::style::Attribute::Bold),
        SetForegroundColor(Color::White),
        MoveUp(lines_to_move_up)
    )?;

    for (i, line) in text.iter().enumerate() {
        if i as u16 >= height { break; }

        let horizontal_pad = match text_align {
            TextAlign::Left => 0,
            TextAlign::Center => (width - line.chars().count() as u16) / 2
        };

        queue!(
            stdout,
            MoveToColumn(x + 3 + horizontal_pad),
            Print(line),
            Print("\n")
        )?;
    }
    queue!(
        stdout,
        MoveDown(lines_to_move_up.saturating_sub(text_count)),
        SetAttribute(crossterm::style::Attribute::Reset)
    )?;

    stdout.flush()
}

fn main() -> io::Result<()> {
    let mut buf = Vec::<u8>::new();
    stdin().read_to_end(&mut buf)?;
    let Ok(text) = String::from_utf8(buf) else {
        execute!(
            stderr(),
            Print("Invalid input!".red())
        )?;
        return Ok(());
    };

    let args: Vec<_> = env::args().collect();
    if args.contains(&"--help".to_string()) {
        println!("Print The World Machine Monitor from a game OneShot");
        println!("Usage: twm-rs [-x X_OFFSET] [-y Y_OFFSET] [-w INNER_WIDTH] [-h INNER_HEIGHT] [-t TOP_HEIGHT] [-c COLOR]");
        return Ok(());
    }
    let mut x: u16 = 1;
    let mut y: u16 = 1;
    let mut width = Argument::None;
    let mut height = Argument::None;
    let mut top_height: u16 = 1;
    let mut color_code: u8 = 92;
    let mut text_alight = TextAlign::Center;
    let mut clear = false;

    let mut args_iter = args.iter();
    args_iter.next();
    loop {
        let Some(arg) = args_iter.next() else {
            break;
        };
        match arg.as_str() {
            "-w" | "--width" => {
                let value = args_iter.next().expect("Expected a value");
                width = value.parse::<Argument<u16>>().expect("Expected u16 or auto");
            },
            "-h" | "--height" => {
                let value = args_iter.next().expect("Expected a value");
                height = value.parse::<Argument<u16>>().expect("Expected u16 or auto");
            },
            "-t" | "--top-height" => {
                let value = args_iter.next().expect("Expected a value");
                top_height = value.parse::<u16>().expect("Expected u16");
            },
            "-x" => {
                let value = args_iter.next().expect("Expected a value");
                x = value.parse::<u16>().expect("Expected a u16");
            },
            "-y" => {
                let value = args_iter.next().expect("Expected a value");
                y = value.parse::<u16>().expect("Expected a u16");
            },
            "-c" | "--color" => {
                let value = args_iter.next().expect("Expected a value");
                color_code = value.parse::<u8>().expect("Expected a u8");
            },
            "-a" | "--align" => {
                let value = args_iter.next().expect("Expected a value");
                text_alight = match value.to_lowercase().as_str() {
                    "left" => TextAlign::Left,
                    "center" => TextAlign::Center,
                    _ => panic!("Unexpected text align value")
                };
            },
            "--clear" => {
                clear = true;
            }
            other => panic!("Unexpeted argument: {}", other) 
        }
    }

    let text_lines: Vec<&str> = text.trim().lines().collect();

    let width = match width {
        Argument::Some(w) => w,
        Argument::Auto => text_lines.iter().map(|line| line.chars().count() as u16).max().unwrap_or(0),
        Argument::None => panic!("No width specified")
    };

    let height = match height {
        Argument::Some(h) => h,
        Argument::Auto => text_lines.len() as u16,
        Argument::None => panic!("No width specified")
    };

    draw(
        x, y,
        width,
        height,
        top_height,
        color_code,
        text.trim().lines().collect(),
        text_alight,
        clear
    )?;
    Ok(())
}

