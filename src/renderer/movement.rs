use rand::random_range;

pub struct Direction {
    pub dx: i8,
    pub dy: i8,
}

impl Direction {
    pub fn random() -> Self {
        Self {
            dx: rand_step_signed(),
            dy: rand_step_signed(),
        }
    }

    pub fn bounce(&mut self, hit_x: bool, hit_y: bool) {
        if hit_x {
            self.dx = -sign(self.dx) * rand_step();
        }
        if hit_y {
            self.dy = -sign(self.dy);
            self.dx = sign(self.dx) * rand_step();
            // self.dy = -sign(self.dy) * rand_step();
        }
    }
}

pub struct Position {
    pub x: i16,
    pub y: i16,
}

impl Position {
    pub fn new(cols: u16, rows: u16) -> Self {
        Self {
            x: cols as i16 / 2,
            y: rows as i16 / 2,
        }
    }

    pub fn update(&mut self, direction: &Direction) {
        self.x += direction.dx as i16;
        self.y += direction.dy as i16;
    }

    pub fn predict_collision(
        &self,
        direction: &Direction,
        content_w: u16,
        content_h: u16,
        cols: u16,
        rows: u16,
    ) -> (bool, bool) {
        if content_w >= cols || content_h >= rows {
            return (false, false);
        }
        let next_x = self.x + direction.dx as i16;
        let next_y = self.y + direction.dy as i16;
        let max_x = cols as i16 - content_w as i16;
        let max_y = rows as i16 - content_h as i16;
        let hit_x = next_x < 0 || next_x > max_x;
        let hit_y = next_y < 0 || next_y > max_y;
        (hit_x, hit_y)
    }
}

fn rand_step() -> i8 {
    if random_range(0..2) == 0 {
        1
    } else {
        2
    }
}

fn rand_step_signed() -> i8 {
    let mag = rand_step();
    if random_range(0..2) == 0 {
        -mag
    } else {
        mag
    }
}

fn sign(v: i8) -> i8 {
    if v < 0 {
        -1
    } else {
        1
    }
}
