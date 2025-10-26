// Объявление констант в Rust
const MAX_POINTS: u32 = 100_000; // Константа в стиле camelCase
const PI: f64 = 3.14159;        // Константа в SCREAMING_SNAKE_CASE

// Константа с вычисляемым значением (вычисляется на этапе компиляции)
const SECONDS_IN_HOUR: u32 = 60 * 60;
const ARRAY_SIZE: usize = (MAX_POINTS / 10) as usize;

// Константа с явно указанным типом
const DEFAULT_TEMPERATURE: i32 = -60;

fn main() {
    // Использование констант
    println!("Максимальное количество очков: {}", MAX_POINTS);
    println!("Значение PI: {}", PI);
    println!("Секунд в часе: {}", SECONDS_IN_HOUR);
    
    // Массив с размером из константы
    let array = [0; ARRAY_SIZE];
    println!("Размер массива: {}", array.len());
    
    // Константы в выражениях
    let circle_area = PI * 2.0 * 2.0;
    println!("Площадь круга радиусом 2: {:.2}", circle_area);
    
    // Сравнение с константой
    let current_points = 85_000;
    let percentage = (current_points as f64 / MAX_POINTS as f64) * 100.0;
    println!("Заполнено: {:.1}%", percentage);
}

// Константа может быть объявлена в любой области видимости
mod game {
    pub const STARTING_LEVEL: u8 = 1;
    
    pub fn print_level() {
        println!("Стартовый уровень: {}", STARTING_LEVEL);
    }
}

// Вызов функции из модуля
//game::print_level();
