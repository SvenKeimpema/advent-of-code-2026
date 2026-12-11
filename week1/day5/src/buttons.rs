pub struct Multiply {
    factor: i64,
}

impl Multiply {
    pub fn new(c: char) -> Self {
        Self {
            factor: c as i64 - 0x30,
        }
    }

    fn button(&self, num: &mut i64) {
        *num *= self.factor;
    }
}

pub struct Divide {
    factor: i64,
}

impl Divide {
    pub fn new(c: char) -> Self {
        Self {
            factor: c as i64 - 0x30,
        }
    }

    fn button(&self, num: &mut i64) {
        *num /= self.factor;
    }
}

pub struct AddNum {
    n: i64,
}

impl AddNum {
    pub fn new(c: char) -> Self {
        Self { n: c as i64 - 0x30 }
    }

    fn button(&self, num: &mut i64) {
        *num *= 10;
        *num += self.n;
    }
}

pub struct Oct {}

impl Oct {
    pub fn new() -> Self {
        Self {}
    }

    fn button(&self, num: &mut i64) {
        let mut result: i64 = 0;
        let mut multiplier: i64 = 1;

        while *num != 0 {
            let rem = *num % 8;
            result += rem * multiplier;
            *num /= 8;
            multiplier *= 10;
        }

        *num = result;
    }
}

pub struct Bksp {}

impl Bksp {
    pub fn new() -> Self {
        Self {}
    }

    fn button(&self, num: &mut i64) {
        *num = ((*num as f64) / 10f64) as i64
    }
}

pub struct ChangeNum {
    from: char,
    to: char,
}

impl ChangeNum {
    pub fn new(from: char, to: char) -> Self {
        Self { from, to }
    }

    fn button(&self, num: &mut i64) {
        let mut chars: Vec<char> = num.to_string().chars().collect();
        for idx in 0..chars.len() {
            if chars[idx] == self.from {
                chars[idx] = self.to.clone();
            }
        }

        let s: String = chars.into_iter().collect();
        *num = s.parse().unwrap();
    }
}

pub enum Button {
    Multiply(Multiply),
    AddNum(AddNum),
    Divide(Divide),
    Oct(Oct),
    Bksp(Bksp),
    ChangeNum(ChangeNum),
}

impl Button {
    pub fn button(&self, num: &mut i64) {
        match self {
            Button::Multiply(button) => button.button(num),
            Button::AddNum(button) => button.button(num),
            Button::Divide(button) => button.button(num),
            Button::Oct(button) => button.button(num),
            Button::Bksp(button) => button.button(num),
            Button::ChangeNum(button) => button.button(num),
        }
    }
}
