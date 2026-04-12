use std::io;
use eframe::egui;

fn main() -> Result<(), eframe::Error> {
    let options = eframe::NativeOptions::default();
    eframe::run_native(
        "Мой Алгоритм",
        options,
        Box::new(|_cc| Box::new(MyApp::default())),
    )
}

struct MyApp {
    input: String,
    result: String,
}

impl Default for MyApp {
    fn default() -> Self {
        Self { input: String::new(), result: String::from("Введите число") }
    }
}

impl eframe::App for MyApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("Вычисление на Rust");
            ui.add(egui::TextEdit::singleline(&mut self.input).hint_text("Число..."));
            
            if ui.button("Рассчитать").clicked() {
                if let Ok(num) = self.input.parse::<f64>() {
// порядковый номер интересующего числа Фибоначи
//let mut n: u128;

println!("Pleas, input your number the numbers of Fibonachi:");

let mut input = String::new();
io::stdin().read_line(&mut input).expect("Ошибка");
let n: i32 = input.trim().parse().expect("Это не число");


// match io::stdin().read_line(&mut n) {
//     Ok(_) =>{},

//     Err(e) => {
//         println!("Errorer by progrdflamm - {}", e);
//     }
// }


// первые два числа
let mut x_first: u128 = 1;
let mut x_second = 0;

// эта переменная - первое вычисляемое число Фибоначи с порядковым номером = 3, далее порядковый номер текущего числа
let mut xn = 3;

// текущее число Фибоначи
let mut xi: u128 = 0;

   

    while xn <= n {
    //текущее число Фибоначи вычисляем как сумму двух предыдущих
    xi = x_first + x_second;

    //определяем новую пару предыдущих чисел
    x_second = x_first;
    x_first = xi;

    //счетчик порядкового номера
    xn +=1;
}
 if n == 1 { xi = 0;} else if n == 2 { xi = 1;}

println!("The {n}th Fibonacci number = {xi}");

 self.result = format!("Результат: {}", num * 2.0); 
                } else {
                    self.result = "Ошибка: введите число".into();
                }
            }
            ui.label(&self.result);
        });
    }
}
