pub fn ejercicio53(){

    //TODO Realiza una operación aritmética que combine todos los tipos de enteros vistos (i8 a i128) convirtiéndolos todos a i128.

    let numi8:i8=1;
    let numi16:i16=2;
    let numi32:i32=3;
    let numi64:i64=4;
    let numi128:i128=5;

    println!("Todos los tipos de enteros vistos (i8 a i128): {},{},{},{},{} \n",numi8,numi16,numi32,numi64,numi128);

    let suma:i128=numi8 as i128+numi16 as i128+numi32 as i128+numi64 as i128+numi128;
    println!("Todos los tipos de enteros (i8 a i128) ahora son i128:{},{},{},{},{} resutlado de la Suma={}",numi8,numi16,numi32,numi64,numi128,suma);
}