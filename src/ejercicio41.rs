pub fn ejercicio41(){

    //TODO Evalúa la expresión: ( (10 > 5) == (3 < 1) ) && !false. Explica el resultado en un comentario.

    let expresion:bool=((10>5)==(3<1))&& !false;

    /*
     Note
      la Expresion evalua: Si 10>5 =true, si 3<1=false despues evalua  si true==false como esto no es cierto entonces arroja False
        entonces queda false && verdadero=false por que false es false y verdaderoes verdadero una cosa no puede ser verdadera y falsa
        al mismo tiempo es imposible
     */

    println!("expresion:{}",expresion);
}