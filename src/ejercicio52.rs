pub fn ejercicio52(){

    //TODO Determina si un año es bisiesto usando solo operadores lógicos (divisible por 4 Y (no divisible por 100 O divisible por 400)).

    let ano:i32=2026;
    let bisiesto:bool=(ano%4)==0&&((ano%100)!=0||(ano%400)==0);

    println!("{}", bisiesto);
    
}