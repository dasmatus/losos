    let worth = #{ I: 1, V: 5, X: 10, L: 50, C: 100, D: 500, M: 1000 };
    let numerals = password.find_all("[IVXLCDM]+");
    let product = 1;
    for numeral in numerals {
        // From the right: a letter before a larger one counts against it.
        let total = 0;
        let largest = 0;
        for at in 1..=numeral.len() {
            let value = worth[numeral.sub_string(-at, 1)];
            if value < largest {
                total -= min(value, total);
            } else {
                total += value;
                largest = value;
            }
        }
        product = min(product * total, 1000000);
    }
    numerals.len() > 0 && product == NUMBER
