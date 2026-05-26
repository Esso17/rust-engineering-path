// ============================================================
// PHASE 1 — Lesson 02: Structs, Enums, Pattern Matching
//
// Run:  cargo test phase1::lesson02
//
// Mental model before you start:
//
//  Struct = named product type  → HAS a name AND an age AND a score
//  Enum   = named sum type      → IS either Ok OR Err OR Pending
//
// Enums in Rust are discriminated unions — each variant can carry
// different data. This is the foundation of Result, Option, and
// every state machine you'll ever build.
// ============================================================

// ============================================================
// EXERCISE 1 — Define a Struct and implement methods
//
// Define a struct `Point` with fields `x: f64` and `y: f64`.
// Then implement:
//   - `new(x, y)` → constructor
//   - `distance_to(&self, other: &Point) → f64`  (Euclidean distance)
//   - `translate(&mut self, dx: f64, dy: f64)`   (move in place)
//
// Formula: sqrt((x2-x1)^2 + (y2-y1)^2)
// Hint: f64::sqrt(), use the standard power operator or multiply manually.
// ============================================================

// TODO: define the Point struct here
struct Point {
    x: f64,
    y: f64,
}
// TODO: implement Point methods here
impl Point {
    fn new(x: f64, y: f64) -> Self {
        Point { x, y }
    }

    fn distance_to(&self, other: &Point) -> f64 {
        let dx = self.x - other.x;
        let dy = self.y - other.y;
        dx.hypot(dy)
    }

    fn translate(&mut self, dx: f64, dy: f64) {
        self.x += dx;
        self.y += dy;
    }
}
// ============================================================
// EXERCISE 2 — Tuple Structs
//
// A tuple struct is a struct where fields are positional, not named.
// Used for thin wrappers that add type safety.
//
// Define:
//   struct Meters(f64);
//   struct Seconds(f64);
//
// Implement a function `speed(distance: Meters, time: Seconds) -> f64`
// that returns distance / time.
//
// The types prevent you from accidentally passing Seconds as Meters.
// ============================================================

// TODO: define Meters and Seconds here
struct Meters(f64);
struct Seconds(f64);

// TODO: implement speed() here

fn speed(distance: Meters, time: Seconds) -> f64 {
    distance.0 / time.0
}

// ============================================================
// EXERCISE 3 — Enum with Data
//
// Define an enum `Shape` with these variants:
//   Circle { radius: f64 }
//   Rectangle { width: f64, height: f64 }
//   Triangle { base: f64, height: f64 }
//
// Implement a method `area(&self) -> f64` on Shape.
//   Circle area    = π * r²
//   Rectangle area = width * height
//   Triangle area  = 0.5 * base * height
//
// Use std::f64::consts::PI for π.
// ============================================================

// TODO: define Shape enum here
enum Shape {
    Circle { radius: f64 },
    Rectangle { width: f64, height: f64 },
    Triangle { base: f64, height: f64 },
}
// TODO: implement area() on Shape here
impl Shape {
    fn area(&self) -> f64 {
        match self {
            Shape::Circle { radius } => std::f64::consts::PI * radius.powi(2),
            Shape::Rectangle { width, height } => width * height,
            Shape::Triangle { base, height } => 0.5 * base * height,
        }
    }
}
// ============================================================
// EXERCISE 4 — Pattern Matching
//
// Define an enum `Command` with variants:
//   Move { x: i32, y: i32 }
//   Write(String)
//   ChangeColor(u8, u8, u8)
//   Quit
//
// Implement `describe(cmd: &Command) -> String` that returns:
//   Move      → "Move to (x, y)"          e.g. "Move to (3, -5)"
//   Write     → "Write: <text>"           e.g. "Write: hello"
//   ChangeColor → "Color: (r, g, b)"      e.g. "Color: (255, 0, 128)"
//   Quit      → "Quit"
//
// Use a match expression. Every arm must be exhaustive.
// ============================================================

// TODO: define Command enum here
enum Command {
    Move { x: i32, y: i32 },
    Write(String),
    ChangeColor(u8, u8, u8),
    Quit,
}       
// TODO: implement describe() here
fn describe(cmd: &Command) -> String {
    match cmd {
        Command::Move { x, y } => format!("Move to ({}, {})", x, y),
        Command::Write(text) => format!("Write: {}", text),
        Command::ChangeColor(r, g, b) => format!("Color: ({}, {}, {})", r, g, b),
        Command::Quit => "Quit".to_string(),
    }
}
// ============================================================
// EXERCISE 5 — Option and unwrapping safely
//
// Implement `find_first_even(numbers: &[i32]) -> Option<i32>`
// Returns the first even number in the slice, or None if there isn't one.
//
// Then implement `first_even_doubled(numbers: &[i32]) -> i32`
// Returns the first even number doubled, or 0 if none exists.
// Use Option methods only — no match, no if let.
// Hint: .map(), .unwrap_or()
// ============================================================

pub fn find_first_even(numbers: &[i32]) -> Option<i32> {
    numbers.iter().cloned().find(|&n| n % 2 == 0)
}

pub fn first_even_doubled(numbers: &[i32]) -> i32 {
    // TODO: chain Option methods, no match allowed
    find_first_even(numbers).map(|n| n * 2).unwrap_or(0)
}

// ============================================================
// CHALLENGE — A simple state machine
//
// Model a TCP connection as an enum:
//   TcpState::Closed
//   TcpState::Listening
//   TcpState::Connected { peer_addr: String }
//   TcpState::Closing
//
// Implement `transition(state: TcpState, event: &str) -> TcpState`
// Rules:
//   Closed    + "listen"  → Listening
//   Listening + "connect" → Connected { peer_addr: "127.0.0.1".to_string() }
//   Connected + "close"   → Closing
//   Closing   + "done"    → Closed
//   any other combo       → same state, unchanged
//
// The state machine must consume the old state and return the new one.
// (ownership enforces that you can't be in two states simultaneously)
// ============================================================

// TODO: define TcpState enum here
enum TcpState {
    Closed,
    Listening,
    Connected { peer_addr: String },
    Closing,
}   

// TODO: implement transition() here
fn transition(state: TcpState, event: &str) -> TcpState {
    match (state, event) {
        (TcpState::Closed, "listen") => TcpState::Listening,
        (TcpState::Listening, "connect") => TcpState::Connected { peer_addr: "127.0.0.1".to_string() },
        (TcpState::Connected { .. }, "close") => TcpState::Closing,
        (TcpState::Closing, "done") => TcpState::Closed,
        (state, _) => state,
    }
}

// ============================================================
// TESTS
// ============================================================
#[cfg(test)]
mod tests {
    use super::*;

    // --- Exercise 1 ---
    #[test]
    fn test_point_distance() {
        let p1 = Point::new(0.0, 0.0);
        let p2 = Point::new(3.0, 4.0);
        let d = p1.distance_to(&p2);
        assert!((d - 5.0).abs() < 1e-10);
    }

    #[test]
    fn test_point_translate() {
        let mut p = Point::new(1.0, 2.0);
        p.translate(3.0, -1.0);
        assert!((p.x - 4.0).abs() < 1e-10);
        assert!((p.y - 1.0).abs() < 1e-10);
    }

    // --- Exercise 2 ---
    #[test]
    fn test_speed() {
        let d = Meters(100.0);
        let t = Seconds(10.0);
        assert!((speed(d, t) - 10.0).abs() < 1e-10);
    }

    // --- Exercise 3 ---
    #[test]
    fn test_circle_area() {
        let s = Shape::Circle { radius: 1.0 };
        assert!((s.area() - std::f64::consts::PI).abs() < 1e-10);
    }

    #[test]
    fn test_rectangle_area() {
        let s = Shape::Rectangle { width: 4.0, height: 5.0 };
        assert!((s.area() - 20.0).abs() < 1e-10);
    }

    #[test]
    fn test_triangle_area() {
        let s = Shape::Triangle { base: 6.0, height: 4.0 };
        assert!((s.area() - 12.0).abs() < 1e-10);
    }

    // --- Exercise 4 ---
    #[test]
    fn test_describe_move() {
        let cmd = Command::Move { x: 3, y: -5 };
        assert_eq!(describe(&cmd), "Move to (3, -5)");
    }

    #[test]
    fn test_describe_write() {
        let cmd = Command::Write(String::from("hello"));
        assert_eq!(describe(&cmd), "Write: hello");
    }

    #[test]
    fn test_describe_color() {
        let cmd = Command::ChangeColor(255, 0, 128);
        assert_eq!(describe(&cmd), "Color: (255, 0, 128)");
    }

    #[test]
    fn test_describe_quit() {
        let cmd = Command::Quit;
        assert_eq!(describe(&cmd), "Quit");
    }

    // --- Exercise 5 ---
    #[test]
    fn test_find_first_even_found() {
        assert_eq!(find_first_even(&[1, 3, 4, 6]), Some(4));
    }

    #[test]
    fn test_find_first_even_not_found() {
        assert_eq!(find_first_even(&[1, 3, 5]), None);
    }

    #[test]
    fn test_first_even_doubled() {
        assert_eq!(first_even_doubled(&[1, 3, 4, 6]), 8);
    }

    #[test]
    fn test_first_even_doubled_none() {
        assert_eq!(first_even_doubled(&[1, 3, 5]), 0);
    }

    // --- Challenge ---
    #[test]
    fn test_state_machine_happy_path() {
        let s = TcpState::Closed;
        let s = transition(s, "listen");
        let s = transition(s, "connect");
        let s = transition(s, "close");
        let s = transition(s, "done");
        assert!(matches!(s, TcpState::Closed));
    }

    #[test]
    fn test_state_machine_invalid_event() {
        let s = TcpState::Closed;
        let s = transition(s, "connect"); // invalid from Closed
        assert!(matches!(s, TcpState::Closed)); // unchanged
    }

    #[test]
    fn test_state_machine_connected_has_addr() {
        let s = TcpState::Closed;
        let s = transition(s, "listen");
        let s = transition(s, "connect");
        match s {
            TcpState::Connected { ref peer_addr } => {
                assert_eq!(peer_addr, "127.0.0.1");
            }
            _ => panic!("expected Connected state"),
        }
    }
}
