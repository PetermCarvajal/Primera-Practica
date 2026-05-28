pub fn ejercicio29(){

    //TODO Imprime el resultado de: !(true && false) || (10 != 10).

    let num:i32=10;

    let resultado:bool=(true&&false)||(num!=num);

    println!("Resultado:(true&&false)||({}!={})={}",num,num,resultado);

}