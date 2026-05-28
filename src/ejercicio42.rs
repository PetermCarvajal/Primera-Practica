pub fn ejercicio42(){
    
    //TODO Crea una variable mutable que actúe como un interruptor (booleano). Cámbiala de estado 3 veces e imprime su valor final.
    
    let mut interruptor:bool=false; //Apagado
    
    interruptor=true;//Enendido
    interruptor=false;
    interruptor=true;
    
    println!("Resultado:{}",interruptor);
    
}