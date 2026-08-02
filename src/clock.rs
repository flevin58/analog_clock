use chrono::{Timelike, Utc};
use chrono_tz::Europe::Rome;
use raylib::math::{Rectangle, Vector2};
use raylib::prelude::*;

pub struct AnalogClock {
    size: f32,
    position: Vector2,
    hour: i32,
    minute: i32,
    second: i32,
}

impl AnalogClock {
    pub fn init(size: f32, position: Vector2) -> AnalogClock {
        AnalogClock {
            size: size,
            position: position,
            hour: 0,
            minute: 0,
            second: 0,
        }
    }

    pub fn draw(&self, d: &mut RaylibDrawHandle<'_>) {
        self.draw_face(d);
        self.draw_hour_marks(d);
        self.draw_minute_hand(d);
        self.draw_hour_hand(d);
        self.draw_second_hand(d);
        d.draw_circle_v(self.position, 15.0, Color::DARKGRAY);
    }

    pub fn update(&mut self) {
        let rome_time = Utc::now().with_timezone(&Rome);
        self.hour = rome_time.hour() as i32;
        self.minute = rome_time.minute() as i32;
        self.second = rome_time.second() as i32;
    }

    fn draw_face(&self, d: &mut RaylibDrawHandle<'_>) {
        d.draw_circle_v(self.position, self.size, Color::DARKGRAY);
        d.draw_circle_v(self.position, self.size - 30.0, Color::LIGHTGRAY);
        d.draw_circle_v(self.position, self.size - 40.0, Color::RAYWHITE);
    }       

    fn draw_hour_marks(&self, d: &mut RaylibDrawHandle<'_>) {
        let rect = Rectangle {
            x: self.position.x,
            y: self.position.y,
            width: 10.0,
            height: self.size,
        };

        for i in 0..12 {
            d.draw_rectangle_pro(
                rect,
                Vector2::new(rect.width / 2.0, rect.height),
                (i * 30) as f32,
                Color::DARKGRAY,
            );
        }
        d.draw_circle_v(self.position, self.size - 50.0, Color::RAYWHITE);
    }

       fn draw_second_hand(&self, d: &mut RaylibDrawHandle<'_>) {
        self.draw_hand(d, 5.0, self.size * 1.05, self.second * 6, Color::RED, 55.0);
    }

    fn draw_minute_hand(&self, d: &mut RaylibDrawHandle<'_>) {
        self.draw_hand(
            d,
            10.0,
            self.size * 0.7,
            self.minute * 6,
            Color::DARKGRAY,
            0.0,
        );
    }

    fn draw_hour_hand(&self, d: &mut RaylibDrawHandle<'_>) {
        self.draw_hand(
            d,
            15.0,
            self.size * 0.6,
            self.hour * 30 + (self.minute / 60) * 30,
            Color::DARKGRAY,
            0.0,
        );
    }

    fn draw_hand(
        &self,
        d: &mut RaylibDrawHandle<'_>,
        hand_width: f32,
        hand_length: f32,
        angle: i32,
        color: Color,
        offset: f32,
    ) {
        let hand_rect = Rectangle {
            x: self.position.x,
            y: self.position.y,
            width: hand_width,
            height: hand_length,
        };

        let origin = Vector2::new(hand_width / 2.0, hand_length - offset);
        d.draw_rectangle_pro(hand_rect, origin, angle as f32, color);
    }
}
