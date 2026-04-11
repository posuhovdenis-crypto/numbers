use std::io;
fn main() {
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

}
