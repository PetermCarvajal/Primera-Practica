pub fn ejercicio48(){

    //TODO Declara tres variables inmutables y muestra su suma, resta y multiplicación en una sola línea de consola.

    let variable1:i32=9;
    let variable2:i32=3;
    let variable3:i32=10;

    let suma:i32=variable1 + variable2+variable3;
    let resta:i32=variable1 - variable2-variable3;
    let multiplicacion:i32=variable1*variable2*variable3;

    println!("La Suma Resta Mutliplicacion de:{},{},{} da:{},{},{} Respectivamente",variable1,variable2,variable3,suma,resta,multiplicacion);

}