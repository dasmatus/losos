    let found = false;
    for at in 0..password.len() {
        let year = password.sub_string(at, 4);
        if year.matches("^[1-9][0-9]{3}$") {
            let number = year.parse_int();
            if number % 4 == 0 && (number % 100 != 0 || number % 400 == 0) {
                found = true;
            }
        }
    }
    found
