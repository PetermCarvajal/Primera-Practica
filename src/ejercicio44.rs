pub fn ejercicio44() {

    //TODO Declara una variable de tipo usize (usada para memoria) y asígnale el resultado de una multiplicación de dos u32.
    let a: u32 = 9;
    let b: u32 = 3;

    let multiplicacion: u32 = a * b;
    let memoria: usize = multiplicacion as usize;

    println!("{}", memoria);
}