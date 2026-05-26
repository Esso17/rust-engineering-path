// ============================================================
// PHASE 1 — Lesson 01: Ownership & Borrowing
//
// HOW TO WORK THROUGH THIS:
//   cargo test phase1::lesson01   ← run only this lesson's tests
//   cargo test                    ← run everything
//
// Each exercise has a TODO. Replace todo!() with real code.
// Tests will tell you if you got it right.
// Do NOT look ahead — figure it out first.
// ============================================================

// ============================================================
// EXERCISE 1 — Move vs Copy
//
// `i32` is Copy. `String` is not.
// Your job: make the function compile and return the correct value.
//
// Rules:
//  - do NOT use .clone()
//  - do NOT change the function signature
// ============================================================
pub fn sum_of_copy_values() -> i32 {
    let x: i32 = 10;
    let y = x; // x is Copy — this does NOT move x

    return x + y;
}

// ============================================================
// EXERCISE 2 — Ownership Transfer
//
// `takes_and_gives_back` must:
//  - receive ownership of a String
//  - append " world" to it
//  - return ownership back to the caller
//
// The test will verify the final value and that s is usable after.
// ============================================================
pub fn takes_and_gives_back(s: String) -> String {
    // TODO: append " world" to s and return it
    s + " world"
}

// ============================================================
// EXERCISE 3 — Borrow Instead of Move
//
// `first_word` must return the length of the first word in the string.
// A "word" ends at the first space, or at the end of the string.
//
// Rules:
//  - do NOT take ownership (the caller must still own the String after)
//  - signature is fixed: borrow only
//
// Hint: .bytes() gives you an iterator over raw bytes.
//       b' ' is the byte value of a space character.
//       .enumerate() gives (index, value) pairs.
// ============================================================
pub fn first_word(s: &str) -> usize {
    // TODO: find the index of the first space, or return s.len()
        for (i, c) in s.bytes().enumerate() {
            if c == b' ' {
                return i;
            }
        }
        s.len()
}

// ============================================================
// EXERCISE 4 — Mutable Borrow
//
// `prepend_greeting` must modify the string IN PLACE by prepending "Hello, ".
// The caller retains ownership.
//
// Rules:
//  - do NOT return a new String
//  - signature is fixed: take a mutable reference
//
// Hint: you can't prepend directly. Build the new string then assign.
//       String::from("Hello, ") + &*s  or  format!()
// ============================================================
pub fn prepend_greeting(s: &mut String) {
    // TODO: modify s in place so it becomes "Hello, <original>"
    let greeting = String::from("Hello, ");
    *s = greeting + &*s;
}

// ============================================================
// EXERCISE 5 — Multiple Borrows and Scope
//
// This function must:
//  1. create a String "rust"
//  2. create TWO immutable borrows of it
//  3. print both borrows
//  4. then create ONE mutable borrow and append "!"
//  5. return the final String
//
// The borrow checker will force you to think about when borrows end.
// ============================================================
pub fn borrow_then_mutate() -> String {
    let mut s: String= String::from("rust");
    let b1 = &s;
    let b2 = &s;
    println!("b1: {}, b2: {}", b1, b2);
    let b3 = &mut s;
    *b3 += "!";
    s
}

// ============================================================
// EXERCISE 6 — Drop Order
//
// Rust drops variables in REVERSE order of declaration.
// This function must return a Vec<&'static str> showing the drop order
// for variables named "a", "b", "c" declared in that order.
//
// Think: if a is declared first and b second, which drops first?
// ============================================================
pub fn drop_order() -> Vec<&'static str> {
    // TODO: return the names in the order they would be dropped
    // (do NOT actually declare variables — just return the answer)
    return vec!["c", "b", "a"];
}

// ============================================================
// CHALLENGE — Put it all together
//
// Implement a function that:
//  1. Takes a Vec<String> by reference (does not consume it)
//  2. Returns the longest string's length
//  3. If the vec is empty, returns 0
//
// You must NOT clone anything.
// ============================================================
pub fn longest_len(words: &[String]) -> usize {
    words.iter().map(String::len).max().unwrap_or(0)
}

// ============================================================
// TESTS — `cargo test phase1::lesson01` to run
// ============================================================
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sum_of_copy_values() {
        assert_eq!(sum_of_copy_values(), 20);
    }

    #[test]
    fn test_takes_and_gives_back() {
        let s = String::from("hello");
        let result = takes_and_gives_back(s);
        assert_eq!(result, "hello world");
    }

    #[test]
    fn test_first_word_with_space() {
        let s = String::from("hello world");
        let len = first_word(&s);
        assert_eq!(len, 5);
        // s must still be usable — the borrow checker verifies this
        assert_eq!(s.len(), 11);
    }

    #[test]
    fn test_first_word_no_space() {
        let s = String::from("rust");
        assert_eq!(first_word(&s), 4);
    }

    #[test]
    fn test_prepend_greeting() {
        let mut s = String::from("Alice");
        prepend_greeting(&mut s);
        assert_eq!(s, "Hello, Alice");
    }

    #[test]
    fn test_borrow_then_mutate() {
        let result = borrow_then_mutate();
        assert_eq!(result, "rust!");
    }

    #[test]
    fn test_drop_order() {
        let order = drop_order();
        assert_eq!(order, vec!["c", "b", "a"]);
    }

    #[test]
    fn test_longest_len_normal() {
        let words = vec![
            String::from("hi"),
            String::from("hello"),
            String::from("hey"),
        ];
        assert_eq!(longest_len(&words), 5);
    }

    #[test]
    fn test_longest_len_empty() {
        let words: Vec<String> = vec![];
        assert_eq!(longest_len(&words), 0);
    }
}
