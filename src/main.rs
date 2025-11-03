use std::io;
use std::{thread, time::Duration};

fn fahrenheit(temperature: i32) -> i32 {
    (temperature - 32) * 5 / 9
}

fn celcius(temperature: i32) -> i32 {
    (temperature * 9 / 5) + 32
}

fn aplication_loop() {
    loop {
        let mut eleccion: String = String::new();
        println!(
            "Seleccione nro. de operación : \n 1.- Fahrenheit a Celcius. \n 2.- Celcius a Fahrenheit \n 3.- Salir"
        );
        io::stdin()
            .read_line(&mut eleccion)
            .expect("failed to read line");

        let eleccion: u8 = match eleccion.trim().parse() {
            Ok(num) => match num {
                1 => 1,
                2 => 2,
                3 => break,
                _ => {
                    println!("Ingrese una opción valida. ");
                    continue;
                }
            },

            Err(_) => {
                println!("ingrese una opción valida. ");
                continue;
            }
        };
        let medida_inicial: &str;
        let medida_final: &str;
        let mi_funcion: fn(i32) -> i32;
        if eleccion == 1 {
            medida_inicial = "Fahrenheit";
            medida_final = "Celcius";
            mi_funcion = fahrenheit;
        } else {
            medida_inicial = "Celcius";
            medida_final = "Fahrenheit";
            mi_funcion = celcius;
        }
        println!("Ingrese grados {} : ", medida_inicial);

        question_loop(medida_final, mi_funcion);
    }
}

fn question_loop(medida_final: &str, mi_funcion: fn(i32) -> i32) {
    loop {
        let mut temperature = String::new();
        io::stdin()
            .read_line(&mut temperature)
            .expect("failed to read line");

        let temperature: i32 = match temperature.trim().parse() {
            Ok(num) => num,
            Err(_) => {
                println!("Ingrese un número valido");
                continue;
            }
        };

        println!(
            "\n Los grados {} son :  {} \n\n",
            medida_final,
            mi_funcion(temperature)
        );
        thread::sleep(Duration::from_millis(800));
        break;
    }
}

fn main() {
    println!("Transformador de Grados Fahrenheit y Celcius \n");

    aplication_loop();
}
