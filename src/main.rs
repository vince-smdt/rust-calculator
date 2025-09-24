use console::{Key, Term};

#[derive(Debug)]
enum Token {
    None,
    Number(f64),
    Negate,
    Add,
    Subtract,
    Multiply,
    Divide,
    Exponent,
    OpenParenthesis,
    ClosingParenthesis,
}

fn main() {
    println!("Enter an equation by pressing on your keyboard the available symbols displayed on the calculator, then press `=` to see the result!");

    print!("{}", "\n".repeat(26));

    let term = Term::stdout();
    let mut chars: Vec<char> = Vec::new();
    let mut result = String::new();
    let mut err_msg = String::new();

    // Main loop
    loop {
        // Draw calculator and error message if there is one
        draw_calculator(&chars.iter().collect(), &result, &err_msg);

        // Clear error, read input and show result if applicable
        err_msg.clear();
        match term.read_key() {
            Ok(k) => match k {
                /* Output result */
                Key::Enter => match parse_result(&chars.iter().collect()) {
                    Ok(res) => {
                        result = res.to_string();
                        chars.clear();
                    }
                    Err(msg) => {
                        err_msg =
                            format!("Equation couldn't be parsed for the following reason : {msg}")
                    }
                },
                /* Backspace */
                Key::Backspace => {
                    if chars.len() > 0 {
                        chars.truncate(chars.len() - 1);
                    }
                }
                /* All other valid equation chars */
                Key::Char(c) => {
                    match c {
                        '1' | '2' | '3' | '4' | '5' | '6' | '7' | '8' | '9' | '0' | '+' | '-'
                        | '*' | '/' | '^' | '.' | '(' | ')' => chars.push(c),
                        /* Division char aliases */
                        '\\' => chars.push('/'),
                        /* Multiplication char aliases */
                        'x' | 'X' => chars.push('*'),
                        _ => (),
                    }
                }
                _ => (),
            },
            Err(e) => err_msg = format!("Error reading key : `{}`", e),
        }
    }
}

fn draw_calculator(display: &String, result: &String, err_msg: &String) {
    // Move cursor up a certain amount of lines and go to beginning of line
    println!("\x1B[26F");
    // Draw calculator and error message
    println!(
        "
Enter an equation below by typing on your keyboard, then press `=` to see the result!

 _________________________
|  _____________________  |
| |{display:<20} | |
| |                     | |
| | {result:>20}| |
| |_____________________| |
|                         |
|  ___ ___ ___   ___ ___  |
| | BACKSPACE | | ( | ) | |
| |___ ___ ___| |___|___| |
| | 7 | 8 | 9 | | + | - | |
| |___|___|___| |___|___| |
| | 4 | 5 | 6 | |   *   | |
| |___|___|___| |_______| |
| | 1 | 2 | 3 | |   /   | |
| |___|___|___| |_______| |
| | . | 0 | = | |   ^   | |
| |___|___|___| |_______| |
|_________________________|

{err_msg:<100}
"
    );
}

fn parse_result(input: &String) -> Result<f64, String> {
    if input.len() == 0 {
        return Ok(0f64);
    }
    let tokens = tokenise(&input)?;
    resolve(&tokens)
}

fn tokenise(input: &String) -> Result<Vec<Token>, String> {
    let mut tokens: Vec<Token> = vec![];
    let mut digits: Vec<char> = vec![];
    let mut iter = input.chars().peekable();
    let mut number_has_decimal_point = false;

    while let Some(c) = iter.next() {
        // Parse number
        if c.is_numeric() || c == '.' {
            digits.push(c);
            // Make sure number doesn't have multiple decimal points
            if c == '.' {
                if number_has_decimal_point {
                    return Err(String::from("Number cannot have multiple decimal points."));
                }
                number_has_decimal_point = true;
            }
            // Check if we read the whole number
            if iter
                .peek()
                .is_none_or(|peeked| !peeked.is_numeric() && *peeked != '.')
            {
                let number_str: String = digits.drain(..).collect();
                tokens.push(Token::Number(number_str.parse().unwrap()));
                number_has_decimal_point = false;

                // Numbers right before closing parentheses are treated as multiplication
                if iter.peek().is_some_and(|peeked| *peeked == '(') {
                    tokens.push(Token::Multiply);
                }
            }
            continue;
        }

        // Parse any other operator
        match c {
            '+' => tokens.push(Token::Add),
            '-' => {
                let last_token = tokens.last().unwrap_or(&Token::None);
                if tokens.len() == 0 || matches!(last_token, Token::OpenParenthesis) {
                    tokens.push(Token::Negate);
                } else {
                    tokens.push(Token::Subtract);
                }
            }
            '*' => tokens.push(Token::Multiply),
            '/' => tokens.push(Token::Divide),
            '^' => tokens.push(Token::Exponent),
            '(' => tokens.push(Token::OpenParenthesis),
            ')' => {
                tokens.push(Token::ClosingParenthesis);
                if iter.peek().is_some_and(|peeked| *peeked == '(') {
                    // Pairs of parentheses next to each other with no other operator inbetween are treated as multiplication
                    tokens.push(Token::Multiply);
                }
            }
            ' ' => (), /* Ignore whitespace */
            _ => return Err(format!("Invalid character : `{}`", c)),
        }
    }

    Ok(tokens)
}

fn resolve(tokens: &[Token]) -> Result<f64, String> {
    if tokens.len() == 0 {
        return Err(String::from("Invalid equation."));
    }

    if tokens.len() == 1 {
        if let Token::Number(n) = tokens[0] {
            return Ok(n);
        }
        return Err(String::from("Invalid equation."));
    }

    if tokens.len() == 2 {
        if matches!(tokens[0], Token::Negate) {
            if let Token::Number(n) = tokens[1] {
                return Ok(-n);
            }
        }
        return Err(String::from("The equation contains a logical error."));
    }

    let mut parenthesis_level = 0;

    // Handle addition and subtraction
    for (rev_i, t) in tokens.iter().rev().enumerate() {
        let i = tokens.len() - 1 - rev_i;

        if matches!(t, Token::OpenParenthesis) {
            parenthesis_level -= 1;
        } else if matches!(t, Token::ClosingParenthesis) {
            parenthesis_level += 1;
        } else if matches!(t, Token::Add) && parenthesis_level == 0 {
            return Ok(resolve(&tokens[..i])? + resolve(&tokens[i + 1..])?);
        } else if matches!(t, Token::Subtract) && parenthesis_level == 0 {
            return Ok(resolve(&tokens[..i])? - resolve(&tokens[i + 1..])?);
        }
    }

    // Error if open and closed parentheses don't match up
    if parenthesis_level != 0 {
        return Err(String::from(
            "Number of open and closing parentheses don't match.",
        ));
    }

    // Handle multiplication and division
    for (rev_i, t) in tokens.iter().rev().enumerate() {
        let i = tokens.len() - 1 - rev_i;

        if matches!(t, Token::OpenParenthesis) {
            parenthesis_level -= 1;
        } else if matches!(t, Token::ClosingParenthesis) {
            parenthesis_level += 1;
        } else if matches!(t, Token::Multiply) && parenthesis_level == 0 {
            return Ok(resolve(&tokens[..i])? * resolve(&tokens[i + 1..])?);
        } else if matches!(t, Token::Divide) && parenthesis_level == 0 {
            return Ok(resolve(&tokens[..i])? / resolve(&tokens[i + 1..])?);
        }
    }

    // Handle exponentiation
    for (rev_i, t) in tokens.iter().rev().enumerate() {
        let i = tokens.len() - 1 - rev_i;

        if matches!(t, Token::OpenParenthesis) {
            parenthesis_level -= 1;
        } else if matches!(t, Token::ClosingParenthesis) {
            parenthesis_level += 1;
        } else if matches!(t, Token::Exponent) && parenthesis_level == 0 {
            return Ok(f64::powf(
                resolve(&tokens[..i])?,
                resolve(&tokens[i + 1..])?,
            ));
        }
    }

    // Trim tokens if surrounded by parentheses
    if matches!(tokens[0], Token::OpenParenthesis)
        && matches!(tokens.last().unwrap(), Token::ClosingParenthesis)
    {
        return resolve(&tokens[1..tokens.len() - 1]);
    }

    // Handle negation before a pair of parentheses
    if matches!(tokens[0], Token::Negate)
        && matches!(tokens[1], Token::OpenParenthesis)
        && matches!(tokens.last().unwrap(), Token::ClosingParenthesis)
    {
        return Ok(-resolve(&tokens[1..])?);
    }

    Err(String::from("Unsupported operation."))
}
