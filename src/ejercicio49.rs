pub fn ejercicio49(){

    //TODO Calcula el interés simple: I = P * r * t. Define P como u64, r como f64 y t como u32. (Nota: Deberás investigar cómo convertir tipos con as).

    let p:u64=1050000;//Capital
    let r:f64=0.09;//tasa de interes
    let t:u32=12;

    let I:f64=p as f64 * r * t as f64;

    println!("I:{}",I);
    
}