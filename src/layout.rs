//! Layout in logical pixels.

// Tree window: bottom of the screen, CORNER pixels from the edges. From the top: the tree with
// the presents under it, the countdown box with the YukaTech logo in it.
pub const W: f32 = 260.0;
pub const H: f32 = BOX_Y + BOX_H + 4.0;
pub const CORNER: f32 = 6.0;
pub const TREE_W: f32 = 200.0;
pub const TREE_H: f32 = 329.0;
pub const TREE_X: f32 = (W - TREE_W) / 2.0;
pub const TREE_Y: f32 = 32.0; // room above for the star's glow
pub const GROUND_Y: f32 = TREE_Y + 326.0;
pub const BOX_W: f32 = 240.0;
pub const BOX_Y: f32 = GROUND_Y + 14.0;
pub const BOX_H: f32 = 96.0;
// In the box: the year, the time left, and under them the YukaTech logo on a white plate.
pub const CAPTION_SIZE: f32 = 14.0;
pub const CLOCK_SIZE: f32 = 17.0;
// The logo is what is inside the red frame of assets/sign.png, keeping this much of the frame's
// height (white rows above and below the letters are taken out, so they are not squashed),
// without the frame: 400 × 88 pixels of the picture, in which the capitals of "Tech" are 59
// pixels high. It is sized so "Tech" looks one point bigger than the time left: as high as
// the capitals of the bold font (0.73 of its size) at CLOCK_SIZE + 1.
pub const LOGO_KEEP: f32 = 0.6;
pub const LOGO_H: f32 = 0.73 * (CLOCK_SIZE + 1.0) * 88.0 / 59.0;
pub const LOGO_W: f32 = LOGO_H * 400.0 / 88.0;

// Snow over the whole screen: flakes that reach the bottom (just above the panel) pile up there,
// and Santa keeps driving his snowplough across, bouncing along happily, pushing the pile away.
pub const FLAKE_EVERY: f32 = 14.0; // one flake per this many pixels of screen width
pub const COL: f32 = 4.0; // the ground is kept in columns this wide
pub const GROUND_MAX: f32 = 48.0; // deepest the snow gets
pub const GROUND_START: f32 = 14.0; // snow already there when the tree starts
pub const SNOWFALL: f32 = 2.6; // ground built by one landed flake, per pixel of its size
pub const GROUND_LEFT: f32 = 1.0; // what the plough leaves behind
pub const PLOW_W: f32 = 152.0;
pub const PLOW_H: f32 = 88.0;
pub const PLOW_BLADE: f32 = 148.0; // blade's front edge from the picture's left
pub const PLOW_SPEED: f32 = 120.0; // pixels per second
pub const PLOW_FIRST: f64 = 20.0; // seconds before Santa first comes
pub const PLOW_FIRST_TEST: f64 = 2.0;
pub const PLOW_REST: f64 = 45.0; // seconds off screen between two trips
pub const PLOW_REST_TEST: f64 = 3.0;
pub const HOP: f64 = 7.0; // speed of the hops (radians per second)
pub const SPRAY_RATE: f32 = 30.0; // flakes per second thrown up off the blade

// Snow-covered part of the tree (a triangle) where the mouse knocks snow off.
pub const CROWN_TOP: f32 = TREE_Y + 30.0;
pub const CROWN_BOTTOM: f32 = TREE_Y + TREE_H - 15.0;
pub const CROWN_HALF: f32 = TREE_W / 2.0 - 5.0;

// Bell drawn over the pointer while it is on the tree; it hangs from the pointer by its ring.
pub const BELL_W: f32 = 44.0;
pub const BELL_H: f32 = 50.0;
pub const BELL_TIP: (f32, f32) = (22.0, 1.0);
// The star on top of the tree is drawn again, bigger, with a pulsing glow behind it
// (rectangle and centre in tree pixels).
pub const STAR_RECT: (f32, f32, f32, f32) = (78.0, 0.0, 46.0, 37.0);
pub const STAR_CENTER: (f32, f32) = (101.0, 19.0);
pub const STAR_SCALE: f32 = 1.45;
pub const STAR_GLOW_PERIOD: f64 = 1.6; // seconds for one pulse
// Presents on the snow under the tree.
pub const GIFTS_W: f32 = 221.0;
pub const GIFTS_H: f32 = 83.0;
pub const GIFTS_X: f32 = 20.0;
pub const GIFTS_Y: f32 = TREE_Y + 254.0;

pub const GOLD: u32 = 0xFFD54A;

// Fairy lights of the tree picture (x, y pairs in tree pixels). They blink in three groups that
// take turns, so the light seems to run along the strings. Same list in every version.
pub const LIGHTS: &[f32] = &[
    109., 51., 106., 55., 88., 58., 102., 59., 111., 64., 90., 64., 95., 64., 98., 71., 103., 74.,
    109., 74., 115., 77., 122., 77., 128., 78., 85., 78., 79., 78., 121., 84., 79., 84., 106., 86.,
    122., 88., 127., 89., 83., 91., 118., 91., 87., 95., 116., 96., 91., 98., 112., 99., 72., 100.,
    122., 101., 105., 103., 111., 106., 99., 107., 89., 110., 93., 112., 80., 114., 126., 114., 83.,
    115., 65., 116., 139., 116., 97., 116., 73., 120., 64., 121., 102., 122., 77., 126., 105., 126.,
    82., 128., 105., 130., 87., 130., 113., 132., 93., 133., 124., 134., 130., 135., 114., 136.,
    145., 138., 137., 139., 152., 140., 74., 143., 143., 145., 96., 145., 110., 148., 63., 151.,
    120., 153., 67., 154., 98., 158., 91., 158., 119., 158., 72., 159., 83., 160., 136., 162., 104.,
    163., 144., 164., 111., 165., 59., 165., 117., 169., 49., 169., 64., 169., 87., 171., 96., 172.,
    143., 173., 70., 173., 78., 174., 130., 174., 81., 175., 95., 175., 77., 180., 148., 189., 51.,
    190., 109., 190., 142., 194., 53., 194., 59., 199., 138., 200., 73., 203., 153., 204., 127.,
    205., 64., 206., 49., 207., 120., 209., 91., 211., 111., 211., 81., 211., 102., 212., 55., 212.,
    60., 216., 70., 219., 163., 219., 140., 220., 34., 220., 78., 224., 161., 226., 87., 227., 95.,
    230., 102., 233., 58., 233., 108., 236., 156., 237., 117., 240., 28., 240., 148., 240., 173.,
    241., 126., 242., 43., 242., 158., 243., 132., 244., 140., 244., 155., 248., 42., 253., 11.,
    254., 51., 256., 27., 260., 55., 261., 179., 263., 32., 264., 61., 264., 120., 269., 114., 269.,
    71., 269., 177., 270., 103., 272., 36., 273., 80., 274., 40., 276., 89., 276., 172., 277., 22.,
    280., 98., 280., 46., 280., 81., 281., 169., 282., 70., 283., 61., 283., 106., 284., 54., 284.,
    114., 287., 161., 287., 82., 289., 151., 289., 123., 290., 131., 291., 140., 292., 56., 295.,
    139., 300., 120., 300.,
];
pub const LIGHT_PERIOD: f64 = 2.0; // seconds for one on-off round

/// 0 (off) .. 1 (fully on) for one light at time t.
pub fn light_level(t: f64, phase: f64) -> f32 {
    let s = 0.5 + 0.5 * (t * 2.0 * std::f64::consts::PI / LIGHT_PERIOD + phase).sin();
    (s * s) as f32
}

pub fn on_crown(x: f32, y: f32) -> bool {
    if !(CROWN_TOP..=CROWN_BOTTOM).contains(&y) {
        return false;
    }
    let half = CROWN_HALF * (y - CROWN_TOP) / (CROWN_BOTTOM - CROWN_TOP) + 8.0;
    (x - (TREE_X + TREE_W / 2.0)).abs() <= half
}

pub fn on_box(x: f32, y: f32) -> bool {
    x >= (W - BOX_W) / 2.0 && x <= (W + BOX_W) / 2.0 && y >= BOX_Y && y <= BOX_Y + BOX_H
}

/// Small random number generator (xorshift), enough for snowflakes.
pub struct Rnd(u64);

impl Rnd {
    pub fn new() -> Self {
        let seed = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos() as u64)
            .unwrap_or(1)
            | 1;
        Rnd(seed ^ ((std::process::id() as u64) << 32))
    }

    /// 0.0 .. 1.0
    pub fn f(&mut self) -> f32 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        (x >> 40) as f32 / (1u64 << 24) as f32
    }
}
