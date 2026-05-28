pub fn ejercicio55() {

    //TODO Simula un desbordamiento (Overflow): Declara un u8 en 255 y súmale 1. Explica qué sucede en Rust en modo "debug" vs "release".

    /*
    info
     "Desbordamiento"
       es cuando el numero a guardar supera la cantidad de bits que lo pueden almacenar
     */

    let a:u8=255;
    //let desbordamiento:u8=a+1;

    //println!("{}", desbordamiento);

    // Note: En modo debug Marca el siguiente error -> attempt to compute `u8::MAX + 1_u8`, which would overflow
    //Note: en Release sigue como si nada.
}