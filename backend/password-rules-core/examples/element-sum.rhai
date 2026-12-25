    // Every element in the order of its atomic number.
    let elements = `
        H He Li Be B C N O F Ne Na Mg Al Si P S Cl Ar K Ca Sc Ti V Cr Mn
        Fe Co Ni Cu Zn Ga Ge As Se Br Kr Rb Sr Y Zr Nb Mo Tc Ru Rh Pd Ag
        Cd In Sn Sb Te I Xe Cs Ba La Ce Pr Nd Pm Sm Eu Gd Tb Dy Ho Er Tm
        Yb Lu Hf Ta W Re Os Ir Pt Au Hg Tl Pb Bi Po At Rn Fr Ra Ac Th Pa
        U Np Pu Am Cm Bk Cf Es Fm Md No Lr Rf Db Sg Bh Hs Mt Ds Rg Cn Nh
        Fl Mc Lv Ts Og
    `.split();
    let sum = 0;
    let at = 0;
    while at < password.len() {
        // Two letters come first: Co is cobalt, not carbon.
        let long = elements.index_of(password.sub_string(at, 2));
        let short = elements.index_of(password.sub_string(at, 1));
        if long >= 0 {
            sum += long + 1;
            at += 2;
        } else {
            if short >= 0 {
                sum += short + 1;
            }
            at += 1;
        }
    }
    sum == NUMBER
