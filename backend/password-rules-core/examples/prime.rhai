    let length = password.len();
    let prime = length >= 2;
    let by = 2;
    while by * by <= length {
        if length % by == 0 {
            prime = false;
        }
        by += 1;
    }
    prime
