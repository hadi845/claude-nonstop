//! What the program was asked for on its command line. Secrets never come this way.

use notch_core::model::{Edge, Over, State};

#[derive(Debug, Default, PartialEq)]
pub struct Options {
    /// Shows made-up data, without a gateway: all states in turn, or only this one.
    pub demo: Option<Option<State>>,
    pub edge: Option<Edge>,
    pub thin: bool,
    pub numbers: bool,
    pub over: Option<Over>,
    /// Draws for another scaling than the screen's, to see how it looks there.
    pub scale: Option<f32>,
    /// Opens the panel at the start.
    pub open: bool,
    /// Asks the one that's running to end.
    pub quit: bool,
}

impl Options {
    pub fn read(args: impl Iterator<Item = String>) -> Result<Options, String> {
        let mut o = Options::default();
        let mut args = args.peekable();
        while let Some(a) = args.next() {
            match a.as_str() {
                "--demo" => {
                    let state = args.peek().filter(|s| !s.starts_with("--")).map(|s| State::named(s));
                    if state.is_some() {
                        args.next();
                    }
                    o.demo = Some(state);
                }
                "--edge" => {
                    o.edge = Some(match args.next().as_deref() {
                        Some("top") => Edge::Top,
                        Some("left") => Edge::Left,
                        Some("right") => Edge::Right,
                        Some("bottom") => Edge::Bottom,
                        _ => return Err("--edge is top, left, right or bottom".into()),
                    });
                }
                "--over" => {
                    o.over = Some(match args.next().as_deref() {
                        Some("shrink") => Over::Shrink,
                        Some("stay") => Over::Stay,
                        Some("hide") => Over::Hide,
                        _ => return Err("--over is shrink, stay or hide".into()),
                    });
                }
                "--scale" => o.scale = Some(args.next().and_then(|s| s.parse().ok()).filter(|s| (0.5..=4.0).contains(s)).ok_or("--scale is a number like 1.5")?),
                "--thin" => o.thin = true,
                "--numbers" => o.numbers = true,
                "--open" => o.open = true,
                "--quit" => o.quit = true,
                other => return Err(format!("{other} isn't something it knows")),
            }
        }
        Ok(o)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_its_options() {
        let read = |s: &str| Options::read(s.split_whitespace().map(str::to_string));
        assert_eq!(read("").unwrap(), Options::default());
        assert_eq!(read("--demo").unwrap().demo, Some(None));
        let o = read("--demo needs --edge left --numbers").unwrap();
        assert_eq!((o.demo, o.edge, o.numbers), (Some(Some(State::Needs)), Some(Edge::Left), true));
        assert!(read("--token x").is_err());
    }
}
