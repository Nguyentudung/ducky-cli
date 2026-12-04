pub fn push(input: &mut String, c: char) {
    input.push(c);
}

pub fn delete(input: &mut String) {
    input.pop();
}

pub fn clear(input: &mut String) {
    input.clear();
}

pub fn get(input: &str) -> &str {
    input
}
