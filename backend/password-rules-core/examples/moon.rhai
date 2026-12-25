    let looks = ["🌑", "🌒", "🌓", "🌔", "🌕", "🌖", "🌗", "🌘"];
    let found = false;
    // The sky changes slowly, so yesterday's and tomorrow's moon count too.
    for day in [-86400, 0, 86400] {
        // Seconds since the new moon of 6 January 2000, in a month of 29.53 days.
        let age = (now + day - 947182440) % 2551443;
        let phase = (age * 16 / 2551443 + 1) / 2 % 8;
        if password.has(looks[phase]) {
            found = true;
        }
    }
    found
