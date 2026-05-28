pub fn ejercicio39(){

    //TODO Declara una constante para la gravedad (9.81) y calcula la fuerza (m * g) de tres masas diferentes almacenadas en variables

    const GRAVEDAD:f32=9.81;
    let masa:i32=60;
    let fuerza:i32=masa*GRAVEDAD as i32;

    println!("Resultado:{}*{}={}",masa,GRAVEDAD,fuerza);
}