use std::fmt::{Debug, Display, Formatter};
use std::rc::Rc;
use regex::Regex;

pub trait Operation: Debug + Display {
    fn execute(&self, input: i32) -> i32;

    fn parse(input: &str) -> Option<Self>
    where
        Self: Sized;
}

#[derive(Debug)]
pub struct Append {
    pub a: i32,
}

impl Display for Append {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "[{}]", self.a)
    }
}

impl Operation for Append {
    fn execute(&self, input: i32) -> i32 {
        (input * 10) + self.a
    }

    fn parse(input: &str) -> Option<Self> {
        let regex = Regex::new(r"\[(\d+)\]").unwrap();
        if let Some((_, [a])) = regex.captures(input).map(|c| c.extract()) {
            return Some(Append {
                a: a.parse().unwrap(),
            });
        }

        None
    }
}

#[derive(Debug)]
pub struct Multiply {
    pub a: i32,
}

impl Display for Multiply {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "[*{}]", self.a)
    }
}

impl Operation for Multiply {
    fn execute(&self, input: i32) -> i32 {
        self.a * input
    }

    fn parse(input: &str) -> Option<Self> {
        let regex = Regex::new(r"\[\*(\d+)\]").unwrap();
        if let Some((_, [a])) = regex.captures(input).map(|c| c.extract()) {
            return Some(Multiply {
                a: a.parse().unwrap(),
            });
        }

        None
    }
}

#[derive(Debug)]
pub struct Divide {
    pub a: i32,
}

impl Display for Divide {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "[/{}]", self.a)
    }
}

impl Operation for Divide {
    fn execute(&self, input: i32) -> i32 {
        input / self.a
    }

    fn parse(input: &str) -> Option<Self> {
        let regex = Regex::new(r"\[/(\d+)\]").unwrap();
        if let Some((_, [a])) = regex.captures(input).map(|c| c.extract()) {
            return Some(Divide {
                a: a.parse().unwrap(),
            });
        }

        None
    }
}

#[derive(Debug)]
pub struct Replace {
    pub needle: i32,
    pub target: i32,
}

impl Display for Replace {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "[{}->{}]", self.needle, self.target)
    }
}

impl Operation for Replace {
    fn execute(&self, input: i32) -> i32 {
        let mut output = 0;

        if input == 0 && self.needle == 0 {
            return self.target;
        }

        let mut input = input;
        let mut quotient = 1;

        while input > 0 {
            let digit = input % 10;

            if digit == self.needle {
                output += self.target * quotient;
            } else {
                output += digit * quotient;
            }

            input = input / 10;
            quotient = quotient * 10;
        }

        output
    }

    fn parse(input: &str) -> Option<Self> {
        let regex = Regex::new(r"\[(\d+)->(\d+)\]").unwrap();
        if let Some((_, [needle, target])) = regex.captures(input).map(|c| c.extract()) {
            return Some(Replace {
                needle: needle.parse().unwrap(),
                target: target.parse().unwrap(),
            });
        }

        None
    }
}

#[derive(Debug)]
pub struct Octal;

impl Display for Octal {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "[oct]")
    }
}

impl Operation for Octal {
    fn execute(&self, input: i32) -> i32 {
        let mut quotient = 1;
        let mut output = 0;
        let mut input = input;

        while input > 0 {
            let digit = input % 8;

            output += digit * quotient;
            input /= 8;
            quotient *= 10;
        }

        output
    }

    fn parse(input: &str) -> Option<Self> {
        let regex = Regex::new(r"\[oct\]").unwrap();
        if let Some(_) = regex.captures(input) {
            return Some(Octal);
        }

        None
    }
}

#[derive(Debug)]
pub struct Backspace;

impl Display for Backspace {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "[bksp]")
    }
}

impl Operation for Backspace {
    fn execute(&self, input: i32) -> i32 {
        (input - (input % 10)) / 10
    }

    fn parse(input: &str) -> Option<Self> {
        let regex = Regex::new(r"\[bksp\]").unwrap();
        if let Some(_) = regex.captures(input) {
            return Some(Backspace);
        }

        None
    }
}

pub fn parse_operation(input: &str) -> Rc<dyn Operation> {
    if let Some(result) = Append::parse(input) {
        return Rc::new(result);
    }

    if let Some(result) = Multiply::parse(input) {
        return Rc::new(result);
    }

    if let Some(result) = Divide::parse(input) {
        return Rc::new(result);
    }

    if let Some(result) = Replace::parse(input) {
        return Rc::new(result);
    }

    if let Some(result) = Octal::parse(input) {
        return Rc::new(result);
    }

    if let Some(result) = Backspace::parse(input) {
        return Rc::new(result);
    }

    panic!("Operation not found")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_replace() {
        assert_eq!(
            Replace {
                needle: 1,
                target: 8
            }
            .execute(101),
            808
        );
        assert_eq!(
            Replace {
                needle: 1,
                target: 8
            }
            .execute(111),
            888
        );
        assert_eq!(
            Replace {
                needle: 1,
                target: 8
            }
            .execute(312),
            382
        );
    }

    #[test]
    fn test_octal() {
        assert_eq!(Octal.execute(156), 234);
        assert_eq!(Octal.execute(101), 145);
        assert_eq!(Octal.execute(182), 266);
    }

    #[test]
    fn test_bksp() {
        assert_eq!(Backspace.execute(156), 15);
        assert_eq!(Backspace.execute(101), 10);
        assert_eq!(Backspace.execute(182), 18);
    }

    #[test]
    fn test_parse_operation() {
        assert_eq!(parse_operation("[5]").execute(0), 5);
        assert_eq!(parse_operation("[5]").execute(13), 135);
        assert_eq!(parse_operation("[*5]").execute(5), 25);
        assert_eq!(parse_operation("[/5]").execute(6), 1);
        assert_eq!(parse_operation("[/5]").execute(4), 0);
        assert_eq!(parse_operation("[1->5]").execute(123), 523);
        assert_eq!(parse_operation("[0->5]").execute(0), 5);
        assert_eq!(parse_operation("[0->5]").execute(5), 5);
        assert_eq!(parse_operation("[oct]").execute(123), 173);
        assert_eq!(parse_operation("[bksp]").execute(123), 12);
    }
}
