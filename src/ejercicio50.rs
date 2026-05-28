pub fn ejercicio50(){

    //TODO Crea una mega-expresión lógica con al menos 6 comparaciones y 3 operadores lógicos diferentes que resulte en false.

    let edad:i32=27;
    let nombre:&str="Arle";
    let comparacion:bool=((edad>=18)&&(edad%2)==0)||((nombre =="Peter")&&(nombre!="Mierda"))&&((edad<=100)&&(edad>6));
    println!("{}",comparacion);

}