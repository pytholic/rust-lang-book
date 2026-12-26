//! Convert strings to Pig Latin. The first consonant of each word is moved to
//! the end of the word and ay is added, so first becomes irst-fay. Words that
//! start with a vowel have hay added to the end instead (apple becomes
//! apple-hay). Keep in mind the details about UTF-8 encoding!

fn main() {
    // Let's start with a fix string and later maybe we can ask for user input
    let input = "Hello, world! This is a test of Pig Latin conversion.";
    let pig_latin = convert_to_pig_latin(input);
    println!("Original: {}", input);
    println!("Pig Latin: {}", pig_latin);
}

fn convert_to_pig_latin(input: &str) -> String {
    let mut res = String::new();
    let vowels = ['a', 'e', 'i', 'o', 'u', 'A', 'E', 'I', 'O', 'U'];
    let splitted_input = input.split_whitespace();
    for word in splitted_input {
        // Separate trailing punctuation from the word
        let core_word = word.trim_end_matches(|c: char| c.is_ascii_punctuation());
        let punctuation = &word[core_word.len()..];
        let first_char = core_word.chars().next().unwrap_or_default();
        // Check for vowels (a, e, i, o, u) and consonants
        if first_char.is_alphabetic() {
            if vowels.contains(&first_char) {
                res.push_str(&format!("{core_word}-hay{punctuation} "));
            } else {
                let rest_of_word: String = core_word.chars().skip(1).collect();
                res.push_str(&format!("{rest_of_word}-{first_char}ay{punctuation} "));
            }
        } else {
            // If the first character is not alphabetic, just add the word as is
            res.push_str(&format!("{word} "));
        }
    }
    res.trim_end().to_string()
}
