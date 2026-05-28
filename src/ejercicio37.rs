pub fn ejercicio37(){

    //TODO Crea una expresión lógica que sea true solo si un número es mayor que 100, es par y no es 200.

    let numero:i32=165;

    let par:bool=(numero>100)&&(numero%2)==0&&(numero!=200);

    println!("resultado:{}",par);
    
}