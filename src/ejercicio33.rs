pub fn ejercicio33(){

    //TODO Calcula el área de un círculo (PI * r * r) usando f64 y una constante para PI.

    const PI:f64 = 3.1415;
    let radio:f64=32.0;
    let resultado:f64=PI*radio*radio;

    println!("Resultado {}*{}*{}={}",PI,radio,radio,resultado);
}
