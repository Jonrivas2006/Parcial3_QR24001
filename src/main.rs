use std::cmp::max;

// RESPUESTA TEORICA - FASE 1
// ¿Por que usar .take() en las rotaciones?

// .take() reemplaza un Option Some por None y retorna el valor original.
// En las rotaciones se tiene &mut Box<Nodo> y se necesita mover el hijo
// izquierdo o derecho fuera del nodo, Sin .take() no se puede mover el
// valor porque Rust no permite salir de una referencia mutable
// .take() deja el Option en None (estado valido) y da ownership del Box

#[derive(Debug, Clone)]
struct Libro {
    isbn: u32,
    titulo: String,
}

struct Nodo {
    libro: Libro,
    izquierdo: Option<Box<Nodo>>,
    derecho: Option<Box<Nodo>>,
    altura: i32,
}

impl Nodo {
    // Crea un nuevo nodo hoja con altura 1
    fn nuevo(libro: Libro) -> Self {
        Nodo {
            libro,
            izquierdo: None,
            derecho: None,
            altura: 1,
        }
    }
}

// Retorna la altura del nodo. None equivale a altura 0
// as_ref() convierte Option<Box> en Option<&Box> sin consumir.
fn obtener_altura(nodo: &Option<Box<Nodo>>) -> i32 {
    nodo.as_ref().map_or(0, |n| n.altura)
}

// Actualiza la altura del nodo segun la altura de sus hijos
fn actualizar_altura(nodo: &mut Nodo) {
    nodo.altura = 1 + max(
        obtener_altura(&nodo.izquierdo),
        obtener_altura(&nodo.derecho),
    );
}

// Calcula factor de balance: altura_izq - altura_der
fn obtener_balance(nodo: &Nodo) -> i32 {
    obtener_altura(&nodo.izquierdo) - obtener_altura(&nodo.derecho)
}

// Rotacion simple a la derecha
// .take() extrae el hijo izquierdo para convertirlo en nueva raiz
fn rotar_derecha(mut y: Box<Nodo>) -> Box<Nodo> {
    let mut x = y.izquierdo.take().expect("Hijo izquierdo ausente");
    y.izquierdo = x.derecho.take();
    actualizar_altura(&mut y);
    x.derecho = Some(y);
    actualizar_altura(&mut x);
    x
}

// Rotacion simple a la izquierda
fn rotar_izquierda(mut x: Box<Nodo>) -> Box<Nodo> {
    let mut y = x.derecho.take().expect("Hijo derecho ausente");
    x.derecho = y.izquierdo.take();
    actualizar_altura(&mut x);
    y.izquierdo = Some(x);
    actualizar_altura(&mut y);
    y
}

// Inserta un libro en el arbol AVL y mantiene el balance
// Los .take() recursivos permiten mover los hijos a la funcion insertar
fn insertar(nodo_opt: Option<Box<Nodo>>, libro: Libro) -> Box<Nodo> {
    let mut nodo = match nodo_opt {
        None => return Box::new(Nodo::nuevo(libro)),
        Some(n) => n,
    };

    let isbn_nuevo = libro.isbn;
    if isbn_nuevo < nodo.libro.isbn {
        nodo.izquierdo = Some(insertar(nodo.izquierdo.take(), libro));
    } else if isbn_nuevo > nodo.libro.isbn {
        nodo.derecho = Some(insertar(nodo.derecho.take(), libro));
    } else {
        return nodo;
    }

    actualizar_altura(&mut nodo);
    let balance = obtener_balance(&nodo);

    // Caso izquierda-izquierda
    if balance > 1 && isbn_nuevo < nodo.izquierdo.as_ref().unwrap().libro.isbn {
        return rotar_derecha(nodo);
    }
    // Caso derecha-derecha
    if balance < -1 && isbn_nuevo > nodo.derecho.as_ref().unwrap().libro.isbn {
        return rotar_izquierda(nodo);
    }
    // Caso izquierda-derecha
    if balance > 1 && isbn_nuevo > nodo.izquierdo.as_ref().unwrap().libro.isbn {
        let hijo_izq = nodo.izquierdo.take().unwrap();
        nodo.izquierdo = Some(rotar_izquierda(hijo_izq));
        return rotar_derecha(nodo);
    }
    // Caso derecha-izquierda
    if balance < -1 && isbn_nuevo < nodo.derecho.as_ref().unwrap().libro.isbn {
        let hijo_der = nodo.derecho.take().unwrap();
        nodo.derecho = Some(rotar_derecha(hijo_der));
        return rotar_izquierda(nodo);
    }
    nodo
}

// Busca un libro por ISBN y retorna una referencia sin copiar los datos
fn buscar(nodo: &Option<Box<Nodo>>, isbn: u32) -> Option<&Libro> {
    match nodo {
        None => None,
        Some(n) => {
            if isbn < n.libro.isbn {
                buscar(&n.izquierdo, isbn)
            } else if isbn > n.libro.isbn {
                buscar(&n.derecho, isbn)
            } else {
                Some(&n.libro)
            }
        }
    }
}

// Encuentra el ISBN minimo en un subarbol (sucesor in-order)
fn minimo_isbn(nodo: &Option<Box<Nodo>>) -> Option<u32> {
    match nodo {
        None => None,
        Some(n) => {
            if n.izquierdo.is_none() {
                Some(n.libro.isbn)
            } else {
                minimo_isbn(&n.izquierdo)
            }
        }
    }
}

// Elimina un libro y retorna la nueva raiz (puede ser None)
// Actualiza alturas y aplica rotaciones post-eliminacion
fn eliminar(nodo_opt: Option<Box<Nodo>>, isbn: u32) -> Option<Box<Nodo>> {
    let mut nodo = match nodo_opt {
        None => return None,
        Some(n) => n,
    };

    if isbn < nodo.libro.isbn {
        nodo.izquierdo = eliminar(nodo.izquierdo.take(), isbn);
    } else if isbn > nodo.libro.isbn {
        nodo.derecho = eliminar(nodo.derecho.take(), isbn);
    } else {
        // Caso 1: sin hijos o con un solo hijo
        if nodo.izquierdo.is_none() {
            return nodo.derecho.take();
        } else if nodo.derecho.is_none() {
            return nodo.izquierdo.take();
        }

        // Caso 2: dos hijos -> reemplazar con sucesor in-order
        let sucesor_isbn = minimo_isbn(&nodo.derecho).unwrap();
        let libro_sucesor = Libro {
            isbn: sucesor_isbn,
            titulo: nodo.libro.titulo.clone(),
        };
        nodo.libro = libro_sucesor;
        nodo.derecho = eliminar(nodo.derecho.take(), sucesor_isbn);
    }

    actualizar_altura(&mut nodo);
    let balance = obtener_balance(&nodo);

    // Rotaciones post-eliminacion (misma logica que en insertar)
    if balance > 1 && obtener_balance(nodo.izquierdo.as_ref().unwrap()) >= 0 {
        return Some(rotar_derecha(nodo));
    }
    if balance > 1 && obtener_balance(nodo.izquierdo.as_ref().unwrap()) < 0 {
        let hijo_izq = nodo.izquierdo.take().unwrap();
        nodo.izquierdo = Some(rotar_izquierda(hijo_izq));
        return Some(rotar_derecha(nodo));
    }
    if balance < -1 && obtener_balance(nodo.derecho.as_ref().unwrap()) <= 0 {
        return Some(rotar_izquierda(nodo));
    }
    if balance < -1 && obtener_balance(nodo.derecho.as_ref().unwrap()) > 0 {
        let hijo_der = nodo.derecho.take().unwrap();
        nodo.derecho = Some(rotar_derecha(hijo_der));
        return Some(rotar_izquierda(nodo));
    }

    Some(nodo)
}

// Retorna (altura_total, cantidad_nodos, isbn_maximo)
fn estadisticas(nodo: &Option<Box<Nodo>>) -> (i32, usize, Option<u32>) {
    match nodo {
        None => (0, 0, None),
        Some(n) => {
            let (alt_izq, cant_izq, max_izq) = estadisticas(&n.izquierdo);
            let (alt_der, cant_der, max_der) = estadisticas(&n.derecho);
            let altura_actual = 1 + max(alt_izq, alt_der);
            let cantidad_actual = 1 + cant_izq + cant_der;
            let max_actual = max_der.or(Some(n.libro.isbn)).or(max_izq);
            (altura_actual, cantidad_actual, max_actual)
        }
    }
}

// Imprime el arbol rotado 90 grados (derecho -> raiz -> izquierdo)
fn imprimir(nodo: &Option<Box<Nodo>>, nivel: usize) {
    if let Some(n) = nodo {
        imprimir(&n.derecho, nivel + 1);
        println!(
            "{:indent$}[ISBN: {}] {}",
            "",
            n.libro.isbn,
            n.libro.titulo,
            indent = nivel * 4
        );
        imprimir(&n.izquierdo, nivel + 1);
    }
}

// PRUEBA DE ESCRITORIO - FASE 1
// Insercion de [10, 20, 30, 5, 2, 25]
//
// 10 -> raiz
// 20 -> derecha de 10
// 30 -> derecha de 20
// rotacion izquierda sobre 20
// raiz = 20
//      20
//     /  \
//    10  30
//
// 5 -> izquierda de 10
// 2 -> izquierda de 5
// rotacion derecha sobre 10
//
//      20
//     /  \
//    5   30
//   / \
//  2  10
//
// 25 -> izquierda de 30
//
//      20
//     /  \
//    5   30
//   / \   /
//  2  10 25
//
// Rotaciones: izquierda (al insertar 30), derecha (al insertar 2)

fn main() {
    let mut raiz: Option<Box<Nodo>> = None;
    let datos = vec![
        (10, "El Quijote"),
        (20, "1984"),
        (30, "Hamlet"),
        (5, "Fahrenheit 451"),
        (2, "La Odisea"),
        (25, "El Principito"),
    ];

    println!("--- SISTEMA DE INVENTARIO DE LIBRERIA (AVL) ---");

    for (isbn, titulo) in datos {
        let libro = Libro {
            isbn,
            titulo: titulo.to_string(),
        };
        raiz = Some(insertar(raiz.take(), libro));
    }

    println!("\nArbol AVL final:");
    imprimir(&raiz, 0);

    // Pruebas de busqueda
    println!("\n--- PRUEBAS DE BUSQUEDA ---");
    match buscar(&raiz, 20) {
        Some(libro) => println!("Encontrado: ISBN {} - {}", libro.isbn, libro.titulo),
        None => println!("No encontrado: ISBN 20"),
    }
    match buscar(&raiz, 99) {
        Some(libro) => println!("Encontrado: ISBN {} - {}", libro.isbn, libro.titulo),
        None => println!("No encontrado: ISBN 99"),
    }

    // Pruebas de eliminacion
    println!("\n--- PRUEBAS DE ELIMINACION ---");
    println!("Eliminando ISBN 20 (nodo con dos hijos)...");
    raiz = eliminar(raiz, 20);
    imprimir(&raiz, 0);

    println!("\nEliminando ISBN 5 (nodo hoja)...");
    raiz = eliminar(raiz, 5);
    imprimir(&raiz, 0);

    println!("\nEliminando ISBN 2 (nodo con un hijo)...");
    raiz = eliminar(raiz, 2);
    imprimir(&raiz, 0);

    // Estadisticas finales
    println!("\n--- ESTADISTICAS DEL ARBOL ---");
    let (altura, cantidad, max_isbn) = estadisticas(&raiz);
    println!("Altura del arbol: {}", altura);
    println!("Cantidad de nodos: {}", cantidad);
    match max_isbn {
        Some(max) => println!("ISBN mas alto: {}", max),
        None => println!("Arbol vacio"),
    }
    // Prueba de arbol vacio
    println!("\n--- PRUEBA DE ARBOL VACIO ---");
    // se le asigna None al arbol vacio
    let arbol_vacio: Option<Box<Nodo>> = None;
    // se busca en un arbol vacio, deberia devolver None
    match buscar(&arbol_vacio, 100) {
        Some(_) => println!("Error"),
        None => println!("No encontrado: ISBN {}", 100),
    }
}
