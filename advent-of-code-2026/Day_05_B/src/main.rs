use std::collections::HashSet;
use std::fs;
use std::path::Path;

/**
 * Facts:
 * 1- Performing any operation on a 0 always returns the same 0.
 *  - From that we can deduce that we always need to start with a concrete digit otherwise we'll always get 0.
 *  - Notice if we have a replace button like 0->9 we can start by 9 as the first digit as it can act as just pressing 9 when we're just starting
 */

fn main() {
    // Reading input file
    let path = Path::new("./input.txt");
    let file = fs::read_to_string(path).expect("can't find input.txt");

    // Parsing available buttons
    let buttons = parse_input_buttons(file);

    let mut result: HashSet<i32> = HashSet::new();

    // Recursively explore the paths starting from empty string ""
    recursively_solve(String::new(), &buttons, &mut result);

    println!("answer: {}", result.iter().sum::<i32>());
}

fn recursively_solve(path: String, buttons: &Vec<Button>, result: &mut HashSet<i32>) {
    if path.len() <= 4 {
        let path_as_number: i32 = path.parse().unwrap_or(0);
        result.insert(path_as_number);
    }

    for button in buttons {
        let new_path = button.press(path.clone());
        if new_path.len() > 4 {
            continue;
        }
        let as_number: i32 = new_path.parse().unwrap_or(0);
        if result.contains(&as_number) {
            continue;
        }
        result.insert(as_number);
        recursively_solve(new_path, buttons, result);
    }
}

fn parse_input_buttons(input: String) -> Vec<Button> {
    input
        .trim()
        .split(" ")
        .into_iter()
        .map(|b| {
            let inner = b.trim_start_matches('[').trim_end_matches(']');

            if inner.contains("*") {
                Button::Multiply(Multiply {
                    multiplier: inner
                        .trim_start_matches("*")
                        .parse()
                        .expect("can't parse multiplier"),
                })
            } else if inner.contains("/") {
                Button::Divide(Divide {
                    divider: inner
                        .trim_start_matches("/")
                        .parse()
                        .expect("can't parse multiplier"),
                })
            } else if inner.contains("->") {
                Button::Replace(Replace {
                    from: inner.chars().next().unwrap(),
                    to: inner.chars().last().unwrap(),
                })
            } else if inner.contains("oct") {
                Button::Oct(Oct {})
            } else if inner.contains("bksp") {
                Button::Bksp(Bksp {})
            } else {
                Button::Digit(Digit {
                    val: String::from(inner),
                })
            }
        })
        .collect()
}

enum Button {
    Digit(Digit),
    Multiply(Multiply),
    Divide(Divide),
    Replace(Replace),
    Oct(Oct),
    Bksp(Bksp),
}
trait Pressable {
    fn press(&self, curr: String) -> String;
}

impl Pressable for Button {
    fn press(&self, curr: String) -> String {
        match self {
            Button::Digit(b) => b.press(curr),
            Button::Multiply(b) => b.press(curr),
            Button::Divide(b) => b.press(curr),
            Button::Replace(b) => b.press(curr),
            Button::Oct(b) => b.press(curr),
            Button::Bksp(b) => b.press(curr),
        }
    }
}
struct Digit {
    val: String,
}

impl Pressable for Digit {
    fn press(&self, curr: String) -> String {
        let mut curr = curr;
        curr.push_str(&self.val);
        curr.clone()
    }
}

struct Multiply {
    multiplier: i32,
}

impl Pressable for Multiply {
    fn press(&self, curr: String) -> String {
        let mut as_number: i32 = curr.parse().unwrap_or(0);
        as_number *= self.multiplier;
        as_number.to_string()
    }
}

struct Divide {
    divider: i32,
}

impl Pressable for Divide {
    fn press(&self, curr: String) -> String {
        let mut as_number: i32 = curr.parse().unwrap_or(0);
        as_number /= self.divider;
        as_number.to_string()
    }
}

struct Replace {
    from: char,
    to: char,
}

impl Pressable for Replace {
    fn press(&self, curr: String) -> String {
        curr.chars()
            .map(|c| if c == self.from { self.to } else { c })
            .collect()
    }
}

struct Oct {}

impl Pressable for Oct {
    fn press(&self, curr: String) -> String {
        let as_number: i32 = curr.parse().unwrap_or(0);
        let octal = format!("{:o}", as_number);
        octal
    }
}

struct Bksp {}

impl Pressable for Bksp {
    fn press(&self, curr: String) -> String {
        let mut curr = curr;
        curr.pop();
        curr
    }
}
