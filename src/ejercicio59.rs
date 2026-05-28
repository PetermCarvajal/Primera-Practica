pub fn ejercicio59(){

    /*
    TODO
     La Calculadora de Física:
     Usando constantes para la velocidad de la luz y otras variables mutables para distancia y tiempo,
      calcula si un objeto (teórico) ha superado la velocidad de la luz.
      El resultado debe ser un booleano impreso con un placeholder descriptivo.
     */

    const VELOCIDAD_LUZ:f64=299_792_458.0;

    let mut distancia:i32=72;
    let mut tiempo:i32=15;

    let resultado:i32=distancia/tiempo;

    let fisica:bool=resultado as f64>VELOCIDAD_LUZ;

    println!("Resultado:{}",fisica);

}