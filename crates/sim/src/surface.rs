//! What the faces of the town are made of.
//!
//! The scene says it with a pen: `soup.pen(Surface::Brick, snow, wear)` and every face
//! drawn after that is brick, with that much snow lying on it and that worn. The game
//! draws each surface with its own picture (assets/surfaces, made by
//! tools/surfaces/make.py, laid on by assets/shaders/town.wesl). A soup drawn without a
//! pen is in plain colours, as before.

use crate::geom::P2;

/// In the order of tools/surfaces/make.py and of assets/shaders/town.wesl.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum Surface {
    /// One flat colour.
    #[default]
    Plain,
    /// Painted render.
    Plaster,
    /// Small glazed facing tiles in running bond.
    Tile,
    Brick,
    /// Dressed blocks with sunk joints.
    Stone,
    /// Cement render and cast concrete.
    Concrete,
    /// Roofing felt in metre-wide rolls.
    Felt,
    /// Painted profiled sheet, the ribs running down the slope.
    Steel,
    Asphalt,
    /// Footway pavers, 200 x 100 mm.
    Pavers,
    /// Granite slabs, 600 x 300 mm.
    Slabs,
    /// Concrete laid in three-metre bays.
    Yard,
    /// Snow as it fell.
    Snow,
    /// Snow driven and trodden hard.
    Packed,
    Grass,
    Wood,
    /// Paint on asphalt. Its wear is how much of it the tyres have taken.
    Paint,
    /// A window (Soup::window): its frame, its panes and the room behind them are all
    /// drawn by the shader.
    Glass,
    /// The same with the light on.
    Lit,
    /// A shop's board (Soup::sign). The game letters a sheet of them at the start
    /// (facade::TRADES) and the shader sets the words on the board.
    Sign,
    /// The river with its ice gone, laid across the stream. The shader makes the waves.
    Water,
    /// The river as it freezes or breaks up. The shader makes the floes.
    Floes,
}

impl Surface {
    /// Those with a picture of their own, in order. Paint is drawn on asphalt's.
    pub const PICTURED: [Surface; 15] = [
        Surface::Plaster,
        Surface::Tile,
        Surface::Brick,
        Surface::Stone,
        Surface::Concrete,
        Surface::Felt,
        Surface::Steel,
        Surface::Asphalt,
        Surface::Pavers,
        Surface::Slabs,
        Surface::Yard,
        Surface::Snow,
        Surface::Packed,
        Surface::Grass,
        Surface::Wood,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Surface::Plain => "plain",
            Surface::Plaster => "plaster",
            Surface::Tile => "tile",
            Surface::Brick => "brick",
            Surface::Stone => "stone",
            Surface::Concrete => "concrete",
            Surface::Felt => "felt",
            Surface::Steel => "steel",
            Surface::Asphalt => "asphalt",
            Surface::Pavers => "pavers",
            Surface::Slabs => "slabs",
            Surface::Yard => "yard",
            Surface::Snow => "snow",
            Surface::Packed => "packed",
            Surface::Grass => "grass",
            Surface::Wood => "wood",
            Surface::Paint => "paint",
            Surface::Glass => "glass",
            Surface::Lit => "lit",
            Surface::Sign => "sign",
            Surface::Water => "water",
            Surface::Floes => "floes",
        }
    }

    /// A window, dark or lit.
    pub fn is_window(self) -> bool {
        matches!(self, Surface::Glass | Surface::Lit)
    }

    /// How much of the world its picture covers, each way (tools/surfaces/make.py).
    pub fn metres(self) -> f32 {
        match self {
            Surface::Plain | Surface::Paint | Surface::Glass | Surface::Lit | Surface::Sign | Surface::Water | Surface::Floes => 12.0,
            Surface::Plaster => 5.0,
            Surface::Tile => 2.4,
            Surface::Brick => 2.0,
            Surface::Stone => 3.6,
            Surface::Concrete => 4.0,
            Surface::Felt => 8.0,
            Surface::Steel => 4.0,
            Surface::Asphalt => 12.0,
            Surface::Pavers => 2.4,
            Surface::Slabs => 4.8,
            Surface::Yard => 12.0,
            Surface::Snow => 14.0,
            Surface::Packed => 9.0,
            Surface::Grass => 7.0,
            Surface::Wood => 2.0,
        }
    }

    /// From the lowest of its relief to the highest, in metres (tools/surfaces/make.py).
    pub fn depth(self) -> f32 {
        match self {
            Surface::Plain | Surface::Paint | Surface::Glass | Surface::Lit | Surface::Sign | Surface::Water | Surface::Floes => 0.0,
            Surface::Plaster => 0.006,
            Surface::Tile => 0.004,
            Surface::Brick => 0.010,
            Surface::Stone => 0.018,
            Surface::Concrete => 0.008,
            Surface::Felt => 0.022,
            Surface::Steel => 0.045,
            Surface::Asphalt => 0.018,
            Surface::Pavers => 0.010,
            Surface::Slabs => 0.009,
            Surface::Yard => 0.022,
            Surface::Snow => 0.130,
            Surface::Packed => 0.035,
            Surface::Grass => 0.060,
            Surface::Wood => 0.008,
        }
    }

    /// How far its picture can be moved along and down and still meet itself: a brick
    /// along, two courses up. A surface without a pattern fits anywhere.
    pub fn unit(self) -> [f32; 2] {
        match self {
            Surface::Tile => [0.24, 0.12],
            Surface::Brick => [0.25, 0.125],
            Surface::Stone => [0.90, 0.90],
            Surface::Concrete => [0.01, 4.0 / 3.0],
            Surface::Felt => [0.01, 1.0],
            Surface::Steel => [0.25, 2.0],
            Surface::Pavers => [0.40, 0.40],
            Surface::Slabs => [0.60, 0.60],
            Surface::Yard => [3.0, 3.0],
            Surface::Wood => [0.20, 0.01],
            _ => [0.01, 0.01],
        }
    }
}

/// The fractions a vertex carries stay this far from the whole numbers they are added
/// to. A pixel on the edge of a window is worked out from just outside it, where the
/// fraction runs on: with less room than this it would come out as another surface.
const ROOM: f32 = 0.15;

/// How the faces drawn next are made.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Pen {
    pub of: Surface,
    /// How much snow lies on it, 0 to 1: in between it lies in patches and in the
    /// joints. Only what faces up carries any.
    pub snow: f32,
    /// A wall: how dirty the rain has left it. A roof: how rusty. The ground: how far
    /// the snow on it has been walked and driven on. Paint: how much has worn off.
    pub wear: f32,
    /// Which way a pattern on the ground runs, in 128ths of half a turn.
    pub turn: u8,
}

impl Pen {
    pub fn new(of: Surface, snow: f32, wear: f32) -> Pen {
        Pen { of, snow, wear, turn: 0 }
    }

    /// The same, laid along `dir` (a direction on the map).
    pub fn along(self, dir: P2) -> Pen {
        let a = (-dir.y).atan2(dir.x).rem_euclid(std::f32::consts::PI);
        Pen { turn: (a / std::f32::consts::PI * 128.0).round() as u8 % 128, ..self }
    }

    /// The two numbers a vertex carries: which surface and how worn, which way and how
    /// snowy. Whole parts and fractions, so that they stay apart when they are blended
    /// across a face (town.wesl takes them apart again).
    pub fn uv(self) -> [f32; 2] {
        let part = |v: f32| ROOM + (1.0 - 2.0 * ROOM) * v.clamp(0.0, 1.0);
        [f32::from(self.of as u8) + part(self.wear), f32::from(self.turn) + part(self.snow)]
    }

    /// The pen a vertex was drawn with.
    pub fn read(uv: [f32; 2]) -> (u8, f32, u8, f32) {
        let part = |v: f32| ((v - v.floor() - ROOM) / (1.0 - 2.0 * ROOM)).clamp(0.0, 1.0);
        (uv[0] as u8, part(uv[0]), uv[1] as u8, part(uv[1]))
    }
}

/// What kind of window it is: how its sashes are divided and what is behind it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum Window {
    /// White plastic frames: sashes side by side, a fixed light over them.
    Flat = 0,
    /// The old double wooden ones, paint flaking.
    Wood = 1,
    /// The glazing of a balcony closed in: one sash after another, no light above.
    Balcony = 2,
    /// On the stairs: small panes, nobody behind them.
    Stair = 3,
    /// A shop's: tall panes in dark metal, shelves behind.
    Shop = 4,
    /// A shop's glass door.
    Door = 5,
    /// An office or a school: aluminium, blinds.
    Office = 6,
    /// As Flat, behind iron bars.
    Barred = 7,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_vertex_says_what_it_was_drawn_with() {
        for of in Surface::PICTURED.into_iter().chain([Surface::Plain, Surface::Paint, Surface::Glass, Surface::Lit, Surface::Sign, Surface::Water, Surface::Floes]) {
            for (snow, wear) in [(0.0, 0.0), (1.0, 1.0), (0.35, 0.8)] {
                let pen = Pen::new(of, snow, wear).along(P2::new(0.3, -0.8));
                let (s, w, t, n) = Pen::read(pen.uv());
                assert_eq!((s, t), (of as u8, pen.turn));
                assert!((w - wear).abs() < 1.0e-4 && (n - snow).abs() < 1.0e-4);
            }
        }
    }

    /// A pattern lies the same whichever end of the street it is laid from, and the
    /// shader's axis (cos a, sin a in east and south) runs along the street.
    #[test]
    fn paving_runs_along_its_street() {
        for (x, y) in [(1.0, 0.0), (0.0, 1.0), (0.7, 0.7), (-0.4, 0.9), (0.95, -0.3)] {
            let d = P2::new(x, y).norm();
            let pen = Pen::default().along(d);
            assert_eq!(pen.turn, Pen::default().along(d.mul(-1.0)).turn);
            let a = f32::from(pen.turn) * std::f32::consts::PI / 128.0;
            let along = (a.cos() * d.x + a.sin() * -d.y).abs();
            assert!(along > 0.9998, "{x} {y}: {along}");
        }
    }

    /// The table the pictures were made with says the same sizes as this file.
    #[test]
    fn the_pictures_are_the_size_this_file_says() {
        let path = crate::data_dir().parent().unwrap().join("assets/surfaces/surfaces.json");
        let table: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
        let rows = table["surfaces"].as_array().unwrap();
        assert_eq!(rows.len(), Surface::PICTURED.len());
        for (i, (row, s)) in rows.iter().zip(Surface::PICTURED).enumerate() {
            assert_eq!(i + 1, s as usize);
            assert_eq!(row["name"], s.name());
            assert!((row["metres"].as_f64().unwrap() as f32 - s.metres()).abs() < 1.0e-5, "{}", s.name());
            assert!((row["depth"].as_f64().unwrap() as f32 - s.depth()).abs() < 1.0e-5, "{}", s.name());
            // A picture moved by its unit must come round again.
            for u in s.unit() {
                let times = s.metres() / u;
                assert!((times - times.round()).abs() < 1.0e-3, "{}: {times}", s.name());
            }
        }
    }
}
