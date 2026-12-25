//! Chemical elements, read off a text from left to right: a two-letter
//! symbol wins over a one-letter one, and case counts (`Co` is cobalt, `CO`
//! carbon and oxygen).

pub(super) struct Elements<'a> {
    rest: &'a str,
}

impl<'a> Elements<'a> {
    /// The symbols in the order of their atomic numbers, from 1.
    fn table() -> impl Iterator<Item = &'static str> {
        "H He Li Be B C N O F Ne Na Mg Al Si P S Cl Ar K Ca Sc Ti V Cr Mn Fe \
         Co Ni Cu Zn Ga Ge As Se Br Kr Rb Sr Y Zr Nb Mo Tc Ru Rh Pd Ag Cd In \
         Sn Sb Te I Xe Cs Ba La Ce Pr Nd Pm Sm Eu Gd Tb Dy Ho Er Tm Yb Lu Hf \
         Ta W Re Os Ir Pt Au Hg Tl Pb Bi Po At Rn Fr Ra Ac Th Pa U Np Pu Am \
         Cm Bk Cf Es Fm Md No Lr Rf Db Sg Bh Hs Mt Ds Rg Cn Nh Fl Mc Lv Ts Og"
            .split(' ')
    }

    fn number(symbol: &str) -> Option<u32> {
        (1..)
            .zip(Self::table())
            .find_map(|(number, known)| (known == symbol).then_some(number))
    }

    pub(super) fn in_text(text: &'a str) -> Elements<'a> {
        Elements { rest: text }
    }

    pub(super) fn sum(text: &str) -> u32 {
        Elements::in_text(text).filter_map(Elements::number).sum()
    }
}

impl<'a> Iterator for Elements<'a> {
    type Item = &'a str;

    fn next(&mut self) -> Option<&'a str> {
        while let Some(first) = self.rest.chars().next() {
            for length in [2, 1] {
                if let Some(symbol) = self.rest.get(..length) {
                    if Self::number(symbol).is_some() {
                        self.rest = &self.rest[length..];
                        return Some(symbol);
                    }
                }
            }
            self.rest = &self.rest[first.len_utf8()..];
        }
        None
    }
}
