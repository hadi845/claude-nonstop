//! The open panel on the screen. It's made when it opens and let go when it has closed, so it
//! costs nothing in between.

use super::compose::{Clip, Composer, Group, Picture, Stage};
use super::face::icon_pictures;
use notch_core::draw::{self, HALO};
use notch_core::model::Edge;
use notch_core::motion::{Moves, Spring};
use notch_core::panel::{self, Element, IconSpot, Panel, SHADOW};
use notch_core::place::Area;
use windows::core::Result;

/// Closed and open, as the panel moves from one to the other.
#[derive(Clone, Debug)]
pub struct Frame {
    pub edge: Edge,
    pub scale: f32,
    /// The closed notch it grows out of, and the open panel.
    pub closed: Area,
    pub open: Area,
    /// Whether it may move there.
    pub gently: bool,
}

pub struct Open {
    composer: Composer,
    stage: Stage,
    frame: Frame,
    shadow: Group,
    _dark: Picture,
    body: Group,
    clip: Clip,
    _black: Picture,
    flares: [Picture; 2],
    /// The closed notch's icon and rings, which fade as the shape grows.
    before: Group,
    _before: Vec<Picture>,
    content: Group,
    page: Picture,
    icons: Vec<Picture>,
    spots: Vec<IconSpot>,
    mark: Option<Picture>,
    moving: bool,
    pub elements: Vec<Element>,
}

fn part(k: f32, a: f32, b: f32) -> f32 {
    ((k - a) / (b - a)).clamp(0.0, 1.0)
}

impl Open {
    /// `closed` is the picture of the closed notch, with its light around it.
    pub fn new(composer: &Composer, frame: Frame, p: Panel, closed: &notch_core::raster::Bitmap, moving: bool) -> Result<Open> {
        let s = frame.scale;
        let stage = Stage::new(composer)?;
        let room = (SHADOW * s).round();
        stage.place((frame.open.x - room) as i32, (frame.open.y - room) as i32, (frame.open.w + 2.0 * room) as i32, (frame.open.h + 2.0 * room) as i32);
        // The shadow is all blur: drawn at half size, shown at full.
        let dark = stage.picture(&panel::shadow(frame.edge, false, 0.5))?;
        dark.stretched(2.0 * s, 2.0 * s)?;
        let shadow = Group::new(composer)?;
        shadow.add(&dark.visual);
        stage.root.add(&shadow.visual);
        // The black body, cut to a rounded rectangle that grows.
        let black = stage.picture(&draw::black())?;
        black.stretched((frame.open.w + 2.0 * room) / 8.0, (frame.open.h + 2.0 * room) / 8.0)?;
        let body = Group::new(composer)?;
        body.add(&black.visual);
        let clip = Clip::on(composer, &body)?;
        stage.root.add(&body.visual);
        let flares = [stage.picture(&draw::flare(frame.edge, true, s))?, stage.picture(&draw::flare(frame.edge, false, s))?];
        for f in &flares {
            stage.root.add(&f.visual);
        }
        let before = Group::new(composer)?;
        let was = stage.picture(closed)?;
        let halo = HALO * s;
        was.at(frame.closed.x - frame.open.x + room - halo, frame.closed.y - frame.open.y + room - halo);
        before.add(&was.visual);
        stage.root.add(&before.visual);
        let content = Group::new(composer)?;
        content.at(room, room);
        let page = stage.picture(&p.bitmap)?;
        content.add(&page.visual);
        stage.root.add(&content.visual);
        let mut open = Open { composer: composer.clone(), stage, frame, shadow, _dark: dark, body, clip, _black: black, flares, before, _before: vec![was], content, page, icons: Vec::new(), spots: Vec::new(), mark: None, moving, elements: p.elements };
        open.icons(p.icons, moving)?;
        Ok(open)
    }

    fn icons(&mut self, spots: Vec<IconSpot>, moving: bool) -> Result<Vec<Picture>> {
        if spots == self.spots && moving == self.moving && !self.icons.is_empty() {
            return Ok(Vec::new());
        }
        let old = std::mem::take(&mut self.icons);
        for p in &old {
            self.content.remove(&p.visual);
        }
        for i in &spots {
            // The spot's icon keeps its own light; only its movement is the compositor's.
            self.icons.extend(icon_pictures(&self.stage, &self.content, i.state, (i.x, i.y), i.size, self.frame.scale, moving)?);
        }
        self.spots = spots;
        self.moving = moving;
        Ok(old)
    }

    /// New numbers while it's open.
    pub fn update(&mut self, p: Panel, moving: bool) -> Result<()> {
        self.page.draw(&p.bitmap)?;
        self.elements = p.elements;
        let old = self.icons(p.icons, moving)?;
        self.composer.show();
        if !old.is_empty() {
            self.composer.settle();
        }
        Ok(())
    }

    /// Shows which element the pointer or the keyboard is on.
    pub fn mark(&mut self, element: Option<(&Element, bool)>) -> Result<()> {
        let old = self.mark.take();
        if let Some(p) = &old {
            self.content.remove(&p.visual);
        }
        if let Some((e, focus)) = element {
            let (b, x, y) = panel::mark(e, focus, self.frame.scale);
            let p = self.stage.picture(&b)?;
            p.at((x * self.frame.scale).round(), (y * self.frame.scale).round());
            self.content.add(&p.visual);
            self.mark = Some(p);
        }
        self.composer.show();
        if old.is_some() {
            self.composer.settle();
        }
        Ok(())
    }

    /// Grows out of the closed notch, or shrinks back into it. Returns how long that takes (ms).
    pub fn play(&self, opening: bool, spring: Spring, to: Area) -> Result<u32> {
        let f = &self.frame;
        let s = f.scale;
        let room = (SHADOW * s).round();
        let side = f.edge.side();
        let shut = if opening { f.closed } else { to };
        // From here on, k is 0 for closed and 1 for open.
        let at = move |k: f32| if opening { k } else { 1.0 - k };
        let shaped = |g: &dyn Fn(f32) -> f32| if f.gently { spring.shaped(|k| g(at(k))) } else { still(g(at(1.0))) };
        let rel = |a: &Area| (a.x - f.open.x + room, a.y - f.open.y + room, a.x - f.open.x + room + a.w, a.y - f.open.y + room + a.h);
        let (a, b) = (rel(&shut), rel(&f.open));
        let mix = |x: f32, y: f32| move |k: f32| x + (y - x) * k;
        let flare = 6.0 * s;
        let (fx, fy) = if side { (0.0, flare) } else { (flare, 0.0) };
        let (l, t, r, m) = (mix(a.0 + fx, b.0 + fx), mix(a.1 + fy, b.1 + fy), mix(a.2 - fx, b.2 - fx), mix(a.3 - fy, b.3 - fy));
        self.clip.moves([&shaped(&l), &shaped(&t), &shaped(&r), &shaped(&m)])?;
        // The corners away from the edge.
        let corners = match f.edge {
            Edge::Top => [false, false, true, true],
            Edge::Bottom => [true, true, false, false],
            Edge::Left => [false, true, true, false],
            Edge::Right => [true, false, false, true],
        };
        let thick = |k: f32| if side { mix(shut.w, f.open.w)(k) } else { mix(shut.h, f.open.h)(k) };
        self.clip.round(&shaped(&|k| (12.0 + 12.0 * (k * 2.0).clamp(0.0, 1.0)).min(thick(k) / s * 0.6) * s), corners)?;
        // The flares stand at both ends, on the edge.
        let (x0, y0, x1, y1): (Moves, Moves, Moves, Moves) = match f.edge {
            Edge::Top => (shaped(&mix(a.0, b.0)), shaped(&|_| b.1), shaped(&mix(a.2 - flare, b.2 - flare)), shaped(&|_| b.1)),
            Edge::Bottom => (shaped(&mix(a.0, b.0)), shaped(&|_| b.3 - flare), shaped(&mix(a.2 - flare, b.2 - flare)), shaped(&|_| b.3 - flare)),
            Edge::Left => (shaped(&|_| b.0), shaped(&mix(a.1, b.1)), shaped(&|_| b.0), shaped(&mix(a.3 - flare, b.3 - flare))),
            Edge::Right => (shaped(&|_| b.2 - flare), shaped(&mix(a.1, b.1)), shaped(&|_| b.2 - flare), shaped(&mix(a.3 - flare, b.3 - flare))),
        };
        self.flares[0].slide(&x0, &y0)?;
        self.flares[1].slide(&x1, &y1)?;
        self.shadow.fade(&shaped(&|k| part(k, 0.3, 1.0)))?;
        self.before.fade(&shaped(&|k| (1.0 - k * 5.0).clamp(0.0, 1.0)))?;
        self.content.fade(&shaped(&|k| part(k, 0.35, 0.8)))?;
        let (w, h) = (f.open.w, f.open.h);
        let (cx, cy) = match f.edge {
            Edge::Top => (w / 2.0, 0.0),
            Edge::Bottom => (w / 2.0, h),
            Edge::Left => (0.0, h / 2.0),
            Edge::Right => (w, h / 2.0),
        };
        let grow = shaped(&|k| 0.9 + 0.1 * part(k, 0.35, 0.8));
        self.content.scale(&grow, &grow, cx, cy)?;
        let _ = &self.body;
        self.composer.show();
        Ok(if f.gently { (spring.time() * 1000.0) as u32 + 40 } else { 40 })
    }

    /// At rest: without the last trace of a scale, so letters are exactly as they were drawn.
    pub fn rest(&self) {
        self.content.unscaled();
        self.composer.show();
    }

    /// What's under a point of the screen.
    pub fn element_at(&self, x: i32, y: i32) -> Option<usize> {
        let (ux, uy) = ((x as f32 - self.frame.open.x) / self.frame.scale, (y as f32 - self.frame.open.y) / self.frame.scale);
        self.elements.iter().position(|e| e.action.is_some() && Area::new(e.x, e.y, e.w, e.h).holds(ux, uy, 0.0))
    }
    pub fn area(&self) -> Area {
        self.frame.open
    }
    pub fn scale(&self) -> f32 {
        self.frame.scale
    }
}

fn still(v: f32) -> Moves {
    Moves { pieces: Vec::new(), end: 0.0, to: v }
}
