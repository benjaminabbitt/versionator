//! The command line of a step, split into words the way the Go suite's
//! `parseCommand` split it: spaces separate words, single and double quotes
//! group (and are dropped), nothing else is special.

/// The words of `command`, or why it cannot be split.
pub fn split(command: &str) -> Result<Vec<String>, String> {
    let mut words = Vec::new();
    let mut current = String::new();
    let mut in_single = false;
    let mut in_double = false;
    for c in command.chars() {
        match c {
            '\'' if !in_double => in_single = !in_single,
            '"' if !in_single => in_double = !in_double,
            ' ' if !in_single && !in_double => {
                if !current.is_empty() {
                    words.push(std::mem::take(&mut current));
                }
            }
            _ => current.push(c),
        }
    }
    if !current.is_empty() {
        words.push(current);
    }
    if in_single || in_double {
        return Err(format!("unclosed quote in command: {command}"));
    }
    Ok(words)
}

#[cfg(test)]
#[path = "command.test.rs"]
mod tests;
