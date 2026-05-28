pub fn ejercicio58() {
    /*
     TODO
      El Validador Total:
      Crea un sistema de variables que represente a un usuario
       (Nombre como char inicial, Edad u8, Salario f64, Es Activo? bool).
       Realiza una validación lógica: El usuario puede entrar si (es mayor de 18 Y salario > 1000) O (es un usuario "Especial" - usa un bool para esto).
       Muestra:
        todo s los datos y el resultado booleano final con un formato impecable.
     */

    let nombre:&str="Peter";
    let inicial:char='P';
    let edad:u8=27;
    let salario:f64=100000.0;
    let activo:bool=true;
    let especial:bool=false;

    let entrar:bool=((edad>18)&&(salario>1000.0))||especial;

    println!("Datos del Usuario:\nNombre:{0}\nInicial:{1}\nEdad:{2}\nSalario:{3}\nEstatus:{4}\nUsuario Especial:{5}\nEl Usuario {0}, ¿Puede Entrar?:{6}",nombre,inicial,edad,salario,activo,especial,entrar);

}