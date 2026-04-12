use std::io;
use eframe::egui;

fn main() -> Result<(), eframe::Error> {
    let options = eframe::NativeOptions::default();
    eframe::run_native(
        "Числа Фибоначи",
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
        Self { input: String::new(), result: String::from("Ожидаю ввод...") }
    }
}

impl eframe::App for MyApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ctx, |ui| {
            // Центрируем всё содержимое по горизонтали
            ui.vertical_centered(|ui| {
                ui.add_space(10.0); // Небольшой отступ от верхнего края
                
                // Настраиваем заголовок: большой размер и жирный шрифт
                ui.label(
                    egui::RichText::new("Расчет Фибоначчи")
                        .size(28.0)
                        .strong()
                );

                ui.add_space(20.0); // Расстояние до поля ввода

                // Обычный текст, но чуть крупнее
                ui.label(egui::RichText::new("Введите порядковый номер:").size(18.0));

                // Поле ввода (сделаем его пошире)
                ui.add(egui::TextEdit::singleline(&mut self.input).desired_width(100.0));

                ui.add_space(10.0);

                if ui.button(egui::RichText::new("Вычислить").size(20.0)).clicked() {
                    // Ваша логика вычисления
                     let mut x_first: u128 = 1;
                                let mut x_second = 0;

                                // эта переменная - первое вычисляемое число Фибоначи с порядковым номером = 3, далее порядковый номер текущего числа
                                let mut xn = 3;

                                // текущее число Фибоначи
                                let mut xi: u128 = 0;

                                

                                    while xn <= num {
                                    //текущее число Фибоначи вычисляем как сумму двух предыдущих
                                    xi = x_first + x_second;

                                    //определяем новую пару предыдущих чисел
                                    x_second = x_first;
                                    x_first = xi;

                                    //счетчик порядкового номера
                                    xn +=1;
                                }
                                if num == 1 { xi = 0;} else if num == 2 { xi = 1;}
                }

                ui.add_space(20.0);
                ui.label(egui::RichText::new(&self.result).size(22.0).color(egui::Color32::LIGHT_BLUE));
            });
        });
    }
}
            // ui.heading("Введите порядковый номер интересующего числа Фибоначи");
            // ui.add(egui::TextEdit::singleline(&mut self.input).hint_text("Порядковый номер..."));
            
            // if ui.button("Рассчитать").clicked() {
            //     if let Ok(num) = self.input.parse::<i32>() {

                                // первые два числа
//                                 let mut x_first: u128 = 1;
//                                 let mut x_second = 0;

//                                 // эта переменная - первое вычисляемое число Фибоначи с порядковым номером = 3, далее порядковый номер текущего числа
//                                 let mut xn = 3;

//                                 // текущее число Фибоначи
//                                 let mut xi: u128 = 0;

                                

//                                     while xn <= num {
//                                     //текущее число Фибоначи вычисляем как сумму двух предыдущих
//                                     xi = x_first + x_second;

//                                     //определяем новую пару предыдущих чисел
//                                     x_second = x_first;
//                                     x_first = xi;

//                                     //счетчик порядкового номера
//                                     xn +=1;
//                                 }
//                                 if num == 1 { xi = 0;} else if num == 2 { xi = 1;}

//                                 //println!("The {n}th Fibonacci number = {xi}");

//                                 //self.result = format!("Результат: {xi}", num * 2.0);
//                                 self.result = format!("Результат: {xi}"); 
//                                 } else {
//                                         self.result = "Ошибка: введите число".into();
//                                      }
//             }
//             ui.label(&self.result);
//         });
//     }
// }
