#[derive(Debug, Clone, Copy, PartialEq)]
pub struct APConfig {
    pub k: f32,
    pub a: f32,
    pub epsilon: f32,
    pub mu1: f32,
    pub mu2: f32,
    pub d: f32,
}

impl Default for APConfig {
    fn default() -> Self {
        Self {
            k: 8.0,
            a: 0.15,
            epsilon: 0.002,
            mu1: 0.2,
            mu2: 0.3,
            d: 1.0,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct APModel {
    pub width: usize,
    pub height: usize,
    pub u: Vec<f32>,
    pub v: Vec<f32>,
    pub u_next: Vec<f32>,
    pub v_next: Vec<f32>,
    pub conduct: Vec<f32>,
}

impl APModel {
    pub fn new(w: usize, h: usize) -> Self {
        let len = w * h;

        Self {
            width: w,
            height: h,
            u: vec![0.0_f32; len],
            v: vec![0.0_f32; len],
            u_next: vec![0.0_f32; len],
            v_next: vec![0.0_f32; len],
            conduct: vec![1.0_f32; len],
        }
    }

    #[inline]
    fn update_border_cell(&mut self, y: usize, x: usize, config: &APConfig, dt: f32, scale: f32) {
        let i = y * self.width + x;
        let up_y = y.saturating_sub(1);
        let down_y = (y + 1).min(self.height - 1);
        let left_x = x.saturating_sub(1);
        let right_x = (x + 1).min(self.width - 1);

        let orth = self.conduct[y * self.width + left_x] * (self.u[y * self.width + left_x] - self.u[i])
            + self.conduct[y * self.width + right_x] * (self.u[y * self.width + right_x] - self.u[i])
            + self.conduct[up_y * self.width + x] * (self.u[up_y * self.width + x] - self.u[i])
            + self.conduct[down_y * self.width + x] * (self.u[down_y * self.width + x] - self.u[i]);

        let diag = self.conduct[up_y * self.width + left_x] * (self.u[up_y * self.width + left_x] - self.u[i])
            + self.conduct[up_y * self.width + right_x] * (self.u[up_y * self.width + right_x] - self.u[i])
            + self.conduct[down_y * self.width + left_x] * (self.u[down_y * self.width + left_x] - self.u[i])
            + self.conduct[down_y * self.width + right_x] * (self.u[down_y * self.width + right_x] - self.u[i]);

        let du = config.d * (scale * (4.0 * orth + diag))
            - config.k * self.u[i] * (self.u[i] - config.a) * (self.u[i] - 1.0)
            - self.u[i] * self.v[i];
        let eps = config.epsilon + (config.mu1 * self.v[i]) / (self.u[i] + config.mu2);
        let dv = eps * (-self.v[i] - config.k * self.u[i] * (self.u[i] - config.a - 1.0));

        self.u_next[i] = (self.u[i] + dt * du).clamp(0.0, 1.5) * self.conduct[i];
        self.v_next[i] = (self.v[i] + dt * dv).max(0.0) * self.conduct[i];
    }

    pub fn step(&mut self, config: &APConfig, dt: f32, dx: f32) {
        let scale = 1.0 / (6.0 * dx * dx);

        // Compute interior cells only (branchless code allows for SIMD)
        if self.height >= 3 && self.width >= 3 {
            for y in 1..(self.height - 1) {
                let row_up = (y - 1) * self.width;
                let row = y * self.width;
                let row_dn = (y + 1) * self.width;

                let u_up = &self.u[row_up..row_up + self.width];
                let u_mid = &self.u[row..row + self.width];
                let u_dn = &self.u[row_dn..row_dn + self.width];

                let c_up = &self.conduct[row_up..row_up + self.width];
                let c_mid = &self.conduct[row..row + self.width];
                let c_dn = &self.conduct[row_dn..row_dn + self.width];

                let v_mid = &self.v[row..row + self.width];
                let out_u = &mut self.u_next[row..row + self.width];
                let out_v = &mut self.v_next[row..row + self.width];

                for x in 1..(self.width - 1) {
                    let orth = c_mid[x - 1] * (u_mid[x - 1] - u_mid[x])
                        + c_mid[x + 1] * (u_mid[x + 1] - u_mid[x])
                        + c_up[x] * (u_up[x] - u_mid[x])
                        + c_dn[x] * (u_dn[x] - u_mid[x]);

                    let diag = c_up[x - 1] * (u_up[x - 1] - u_mid[x])
                        + c_up[x + 1] * (u_up[x + 1] - u_mid[x])
                        + c_dn[x - 1] * (u_dn[x - 1] - u_mid[x])
                        + c_dn[x + 1] * (u_dn[x + 1] - u_mid[x]);

                    let du = config.d * (scale * (4.0 * orth + diag))
                        - config.k * u_mid[x] * (u_mid[x] - config.a) * (u_mid[x] - 1.0)
                        - u_mid[x] * v_mid[x];
                    let eps = config.epsilon + (config.mu1 * v_mid[x]) / (u_mid[x] + config.mu2);
                    let dv = eps * (-v_mid[x] - config.k * u_mid[x] * (u_mid[x] - config.a - 1.0));

                    out_u[x] = (u_mid[x] + dt * du).clamp(0.0, 1.5) * c_mid[x];
                    out_v[x] = (v_mid[x] + dt * dv).max(0.0) * c_mid[x];
                }
            }
        }

        // Update border cells
        for x in 0..self.width {
            self.update_border_cell(0, x, config, dt, scale);
            if self.height > 1 {
                self.update_border_cell(self.height - 1, x, config, dt, scale);
            }
        }
        for y in 1..self.height.saturating_sub(1) {
            self.update_border_cell(y, 0, config, dt, scale);
            if self.width > 1 {
                self.update_border_cell(y, self.width - 1, config, dt, scale);
            }
        }

        std::mem::swap(&mut self.u, &mut self.u_next);
        std::mem::swap(&mut self.v, &mut self.v_next);
    }

    pub fn stimulate(&mut self, cy: usize, cx: usize, radius: usize, value: f32) {
        let r2 = (radius * radius) as isize;
        for y in cy.saturating_sub(radius)..=(cy + radius).min(self.height - 1) {
            for x in cx.saturating_sub(radius)..=(cx + radius).min(self.width - 1) {
                let dx = x as isize - cx as isize;
                let dy = y as isize - cy as isize;
                if dx * dx + dy * dy <= r2 {
                    let i = y * self.width + x;
                    if self.conduct[i] > 0.0 {
                        self.u[i] = value.clamp(0.0, 1.0);
                    }
                }
            }
        }
    }

    pub fn ablate(&mut self, cy: usize, cx: usize, radius: usize) {
        let r2 = (radius * radius) as isize;
        for y in cy.saturating_sub(radius)..=(cy + radius).min(self.height - 1) {
            for x in cx.saturating_sub(radius)..=(cx + radius).min(self.width - 1) {
                let dx = x as isize - cx as isize;
                let dy = y as isize - cy as isize;
                if dx * dx + dy * dy <= r2 {
                    let i = y * self.width + x;
                    self.conduct[i] = 0.0;
                    self.u[i] = 0.0;
                    self.v[i] = 0.0;
                }
            }
        }
    }

    pub fn heal(&mut self, cy: usize, cx: usize, radius: usize) {
        let r2 = (radius * radius) as isize;
        for y in cy.saturating_sub(radius)..=(cy + radius).min(self.height - 1) {
            for x in cx.saturating_sub(radius)..=(cx + radius).min(self.width - 1) {
                let dx = x as isize - cx as isize;
                let dy = y as isize - cy as isize;
                if dx * dx + dy * dy <= r2 {
                    let i = y * self.width + x;
                    self.conduct[i] = 1.0;
                }
            }
        }
    }

    pub fn defibrillate(&mut self) {
        for (u, &c) in self.u.iter_mut().zip(&self.conduct) {
            *u = c;
        }
    }

    pub fn reset(&mut self) {
        self.u.fill(0.0);
        self.v.fill(0.0);
        self.u_next.fill(0.0);
        self.v_next.fill(0.0);
        self.conduct.fill(1.0);
    }
}

impl Default for APModel {
    fn default() -> Self {
        Self::new(256, 256)
    }
}
