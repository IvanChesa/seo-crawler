//! Spanish titles and texts. Same order as [`crate::checks::RULES`].
//!
//! Written in the Spanish of Spain, with the words people who do SEO use
//! there: title, meta description, canonical, noindex, sitemap. «URL» does not
//! change in the plural.

use super::Explanation;

pub(super) const TITLES: &[(&str, &str)] = &[
    (
        "broken-page",
        "URL interna que responde con un error 4xx o 5xx",
    ),
    ("fetch-error", "URL interna sin respuesta"),
    ("redirect-loop", "Redirección que no termina nunca"),
    ("missing-title", "Página sin <title>"),
    (
        "canonical-broken",
        "Canonical que apunta a una URL que no responde 200",
    ),
    (
        "noindex-in-sitemap",
        "Página con noindex incluida en el sitemap",
    ),
    ("sitemap-non-200", "URL del sitemap que no responde 200"),
    ("mixed-content", "Página HTTPS que carga recursos por HTTP"),
    (
        "redirect-chain",
        "Cadena de redirecciones (dos o más saltos)",
    ),
    (
        "internal-redirect-link",
        "Enlaces internos que apuntan a una URL que redirige",
    ),
    ("broken-external-link", "Enlace externo que da error"),
    (
        "duplicate-title",
        "Mismo <title> en varias páginas indexables",
    ),
    (
        "duplicate-description",
        "Misma meta description en varias páginas indexables",
    ),
    (
        "duplicate-content",
        "Texto idéntico en varias páginas indexables",
    ),
    ("multiple-titles", "Más de un <title>"),
    ("multiple-descriptions", "Más de una meta description"),
    ("multiple-canonicals", "Más de un canonical"),
    ("missing-description", "Página sin meta description"),
    ("missing-h1", "Página sin <h1>"),
    (
        "orphan-page",
        "Página huérfana: está en el sitemap, pero ninguna la enlaza",
    ),
    ("http-page", "Página servida por HTTP, sin cifrar"),
    ("image-missing-alt", "Imágenes sin atributo alt"),
    ("missing-lang", "Etiqueta <html> sin atributo lang"),
    (
        "missing-viewport",
        "Página sin etiqueta viewport (no adaptada al móvil)",
    ),
    ("title-too-long", "Title de más de 60 caracteres"),
    ("title-too-short", "Title de menos de 20 caracteres"),
    (
        "description-too-long",
        "Meta description de más de 160 caracteres",
    ),
    (
        "description-too-short",
        "Meta description de menos de 70 caracteres",
    ),
    ("multiple-h1", "Más de un <h1>"),
    ("missing-canonical", "Página sin canonical"),
    ("canonicalised", "Canonical que apunta a otra URL"),
    ("noindex", "Página con noindex"),
    (
        "blocked-by-robots",
        "URL enlazada, pero bloqueada por robots.txt",
    ),
    (
        "not-in-sitemap",
        "Página indexable que no está en el sitemap",
    ),
    (
        "slow-response",
        "El servidor tardó más de 2 segundos en responder",
    ),
    (
        "deep-page",
        "Página a más de 4 clics de la página de inicio",
    ),
    ("no-sitemap", "No se ha encontrado ningún sitemap XML"),
    ("no-robots-txt", "La web no tiene robots.txt"),
];

pub(super) const TEXTS: &[(&str, Explanation)] = &[
    (
        "broken-page",
        Explanation {
            meaning: "Una URL de esta web responde con un error en vez de con su contenido. Un \
                404 o un 410 indican que ahí no hay nada; un 401 o un 403, que el acceso está \
                denegado; un 5xx, que ha fallado el servidor.",
            why: "Quien sigue un enlace hasta ella acaba en un callejón sin salida, y los \
                buscadores sacan de su índice las páginas que siguen dando error. Los enlaces que \
                le llegan no sirven de nada.",
            fix: "Si la página ha cambiado de dirección, redirige la URL antigua a la nueva con \
                un 301 y actualiza los enlaces. Si ya no existe, quita los enlaces que apuntan a \
                ella. Si es un 5xx, mira los logs del servidor. Si en el navegador se abre bien, \
                puede que el servidor rechace a los rastreadores o limite su velocidad: repite el \
                rastreo más despacio.",
        },
    ),
    (
        "fetch-error",
        Explanation {
            meaning: "El rastreador pidió esta URL y no recibió una respuesta válida: se agotó el \
                tiempo de espera, falló la conexión, no se encontró el dominio o no se aceptó el \
                certificado de seguridad. El detalle de cada URL dice cuál fue el motivo.",
            why: "Ni siquiera hay una página de error que enseñar. Quien la visita espera para \
                nada, y los buscadores no pueden leerla.",
            fix: "Abre la URL en el navegador para ver si falla siempre. Si es así, revisa el \
                dominio del enlace, el certificado y el servidor. Si solo le falla al rastreador, \
                puede que lo bloquee un firewall o que el servidor no dé abasto: repite el \
                rastreo más despacio.",
        },
    ),
    (
        "redirect-loop",
        Explanation {
            meaning: "Esta URL redirige a sí misma o a otras que acaban volviendo a una dirección \
                ya visitada. Nunca se llega a ninguna página. Cada bucle aparece una sola vez: en \
                la primera URL que lleva hasta él o, si no hay ninguna, en una de las suyas.",
            why: "El navegador se rinde y muestra un error, y los buscadores no tienen nada que \
                indexar.",
            fix: "Sigue los saltos que aparecen junto a la URL y corrige la redirección que \
                vuelve atrás, para que el recorrido termine en una página que responda 200. Lo \
                habitual es que haya dos reglas que se contradicen: por ejemplo, una añade la \
                barra final y otra la quita. Si la URL redirige a sí misma, puede que esté \
                esperando una cookie, y los rastreadores no suelen guardarlas: haz que responda \
                también sin ella.",
        },
    ),
    (
        "missing-title",
        Explanation {
            meaning: "La página no tiene `<title>` en el `<head>`, o lo tiene vacío.",
            why: "El title suele ser el titular de la página en los resultados de búsqueda y el \
                texto de su pestaña en el navegador. Si falta, los buscadores tienen que \
                inventarse uno a partir del resto de la página.",
            fix: "Añade un `<title>` que diga de qué trata esta página y que no se repita en \
                ninguna otra. Una buena longitud es entre 20 y 60 caracteres.",
        },
    ),
    (
        "canonical-broken",
        Explanation {
            meaning: "El canonical de la página señala otra URL como versión principal, pero esa \
                URL redirige, da error, no responde o está bloqueada por robots.txt. Solo se \
                comprueban los canonicals que apuntan a una URL vista en este rastreo.",
            why: "Con el canonical pides a los buscadores que muestren la otra URL en lugar de \
                esta. Si no pueden usarla, puede que no te hagan caso y elijan por su cuenta, o \
                que no muestren ninguna de las dos.",
            fix: "Apunta el canonical a la dirección final de una página que responda 200 y sea \
                indexable. Si la versión principal es esta, su canonical debe ser su propia URL.",
        },
    ),
    (
        "noindex-in-sitemap",
        Explanation {
            meaning: "El sitemap incluye esta página, que pide a los buscadores que no la indexen \
                (noindex).",
            why: "Son dos mensajes contradictorios: el sitemap propone la página para los \
                resultados de búsqueda y la propia página dice que no. Los buscadores hacen caso \
                al noindex, así que no aparecerá.",
            fix: "Decide cuál de los dos vale. Si la página debe aparecer en los resultados, \
                quita el noindex. Si no, sácala del sitemap.",
        },
    ),
    (
        "sitemap-non-200",
        Explanation {
            meaning: "El sitemap incluye una URL que no lleva a una página: redirige, da error o \
                no responde.",
            why: "El sitemap es la lista de páginas que quieres que visiten los buscadores. Cada \
                URL que no funciona les hace perder una visita y resta fiabilidad a la lista.",
            fix: "Cambia las URL que redirigen por su dirección final y quita las que ya no \
                existen. Si el sitemap se genera solo, corrige la herramienta que lo crea para \
                que no vuelvan a aparecer. Si la página debería funcionar, arregla la página.",
        },
    ),
    (
        "mixed-content",
        Explanation {
            meaning: "Esta página se sirve por HTTPS, pero su HTML carga imágenes, scripts, \
                estilos, iframes, audio o vídeo desde direcciones `http://`.",
            why: "Los navegadores bloquean los scripts, los estilos y los iframes inseguros, así \
                que puede haber partes de la página que no funcionen. Las imágenes, el audio y el \
                vídeo pueden no cargarse, o hacer que el navegador deje de mostrar la página como \
                segura.",
            fix: "Cambia esas direcciones a `https://`. Si el otro servidor no admite HTTPS, sube \
                el archivo a tu web o quítalo.",
        },
    ),
    (
        "redirect-chain",
        Explanation {
            meaning: "Esta URL redirige a otra que también redirige: hacen falta dos o más saltos \
                para llegar al final. Cada cadena aparece una sola vez, en su primera URL.",
            why: "Cada salto retrasa la carga de la página, y los buscadores pueden abandonar las \
                cadenas muy largas.",
            fix: "Redirige la primera URL directamente a la final y haz lo mismo con las \
                intermedias. Después, actualiza los enlaces que siguen usando las direcciones \
                antiguas.",
        },
    ),
    (
        "internal-redirect-link",
        Explanation {
            meaning: "Hay páginas de esta web que enlazan a esta URL, y esta URL redirige a otra \
                dirección.",
            why: "Los enlaces funcionan, pero cada clic y cada visita de un buscador da un paso \
                de más. Suele significar que una página cambió de dirección y nadie actualizó los \
                enlaces.",
            fix: "Cambia los enlaces para que apunten a la dirección final. Si el enlace está en \
                un menú o en el pie, basta un cambio en la plantilla para corregir todas las \
                páginas. Si la redirección es intencionada, por ejemplo para elegir el idioma, \
                puedes dejar los enlaces como están.",
        },
    ),
    (
        "broken-external-link",
        Explanation {
            meaning: "Esta web enlaza a una dirección de otra web que da error o no responde. Los \
                enlaces externos solo se comprueban con `--check-external`.",
            why: "Quien sigue el enlace no encuentra nada, y lo que el enlace respaldaba se queda \
                sin su fuente.",
            fix: "Antes de nada, abre la dirección en el navegador: hay webs que rechazan a los \
                rastreadores y funcionan bien para las personas. Si de verdad está rota, enlaza a \
                la dirección nueva o a otra fuente, o quita el enlace.",
        },
    ),
    (
        "duplicate-title",
        Explanation {
            meaning: "Dos o más páginas que pueden aparecer en los resultados de búsqueda tienen \
                el mismo title. Al comparar no se distinguen mayúsculas y minúsculas.",
            why: "Ni las personas ni los buscadores pueden distinguir esas páginas por el title, \
                así que en los resultados puede salir una que no es la que tú elegirías.",
            fix: "Pon en cada página un title que diga qué tiene de distinto. Si en realidad son \
                la misma página, quédate con una y redirige las demás a ella, o ponla como su \
                canonical.",
        },
    ),
    (
        "duplicate-description",
        Explanation {
            meaning: "Dos o más páginas que pueden aparecer en los resultados de búsqueda tienen \
                la misma meta description. Al comparar no se distinguen mayúsculas y minúsculas.",
            why: "La meta description puede aparecer debajo del title en los resultados de \
                búsqueda. Si se repite, no dice qué ofrece cada página, y los buscadores suelen \
                cambiarla por un texto de la propia página.",
            fix: "Escribe una para cada página, empezando por las más importantes. En las demás \
                es mejor no poner ninguna que repetirla: los buscadores elegirán un fragmento de \
                la página.",
        },
    ),
    (
        "duplicate-content",
        Explanation {
            meaning: "Dos o más páginas que pueden aparecer en los resultados de búsqueda tienen \
                exactamente el mismo texto, incluidos los menús y el pie.",
            why: "Los buscadores suelen mostrar solo una de las copias, y puede que no sea la que \
                quieres. Además, los enlaces se reparten entre varias direcciones.",
            fix: "Elige la versión que quieres conservar. Redirige las demás a ella o, si tienen \
                que seguir publicadas, ponla como su canonical. Si en el navegador se ven \
                distintas, lo más probable es que su contenido se añada con JavaScript, que este \
                rastreador no ejecuta: comprueba que el servidor envía el texto de cada página.",
        },
    ),
    (
        "multiple-titles",
        Explanation {
            meaning: "La página tiene más de un `<title>` en el `<head>`.",
            why: "Solo se puede usar uno. Los navegadores muestran el primero, y los buscadores \
                quizá no elijan el que tú querías.",
            fix: "Deja un solo `<title>` y quita los demás. Lo habitual es que lo escriban dos \
                partes de la web, como el tema y un plugin de SEO: desactívalo en una de ellas.",
        },
    ),
    (
        "multiple-descriptions",
        Explanation {
            meaning: "La página tiene más de una meta description.",
            why: "No puedes saber cuál usarán los buscadores, y puede que no usen ninguna.",
            fix: "Deja una sola y quita las demás. Lo habitual es que la escriban dos partes de \
                la web, como el tema y un plugin de SEO: desactívala en una de ellas.",
        },
    ),
    (
        "multiple-canonicals",
        Explanation {
            meaning: "La página tiene más de un canonical, la etiqueta que señala su versión \
                principal. Aparece aquí aunque todos indiquen la misma URL.",
            why: "Si los canonicals señalan URL distintas, lo más probable es que los buscadores \
                los ignoren todos y elijan la versión principal por su cuenta. Si coinciden, \
                todavía no pasa nada, pero bastaría con cambiar uno para crear el conflicto.",
            fix: "Deja un solo `<link rel=\"canonical\">` en el `<head>`, con la URL correcta. Lo \
                habitual es que lo escriban dos partes de la web, como el tema y un plugin de \
                SEO: desactívalo en una de ellas.",
        },
    ),
    (
        "missing-description",
        Explanation {
            meaning: "La página no tiene meta description, o la tiene vacía.",
            why: "Los buscadores mostrarán debajo del title un fragmento de la página. Muchas \
                veces queda bien, pero pierdes la ocasión de explicar con tus palabras por qué \
                merece la visita.",
            fix: "Escribe una para las páginas que más te importan en buscadores, de entre 70 y \
                160 caracteres. Si tienes muchas páginas parecidas, genérala con una plantilla \
                que incluya los datos de cada una.",
        },
    ),
    (
        "missing-h1",
        Explanation {
            meaning: "La página no tiene un encabezado principal (`<h1>`) con texto. También \
                aparece aquí si dentro del `<h1>` solo hay una imagen, como un logotipo.",
            why: "El encabezado principal dice a las personas y a los buscadores de qué trata la \
                página. Quien usa un lector de pantalla suele moverse por ella de encabezado en \
                encabezado.",
            fix: "Añade un `<h1>` con el tema de la página al principio del contenido. Si ya se \
                ve un titular grande, quizá solo le falte la etiqueta correcta.",
        },
    ),
    (
        "orphan-page",
        Explanation {
            meaning: "El sitemap incluye esta página, pero el rastreador no ha encontrado ningún \
                camino de enlaces que lleve hasta ella desde la página de inicio.",
            why: "Quien navegue por la web no la encontrará, y para los buscadores la falta de \
                enlaces es señal de que importa poco. A veces es una página antigua que nadie se \
                acordó de quitar.",
            fix: "Si la página es útil, enlázala desde la sección que le corresponda. Si no, \
                bórrala y sácala del sitemap. Si en el navegador ves un enlace hacia ella, lo más \
                probable es que se añada con JavaScript, que este rastreador no ejecuta.",
        },
    ),
    (
        "http-page",
        Explanation {
            meaning: "La página se sirve por `http://`, sin cifrar. Las de tu propio ordenador \
                (`localhost`, `127.0.0.1`) no se cuentan: ahí es normal no usar HTTPS.",
            why: "El navegador la marca como no segura, lo que se escribe en ella se puede leer \
                por el camino y los buscadores prefieren la versión HTTPS cuando existe.",
            fix: "Instala un certificado: muchos hostings lo incluyen gratis. Después, redirige \
                cada URL `http://` a su versión `https://` con un 301 y actualiza los enlaces y el \
                sitemap.",
        },
    ),
    (
        "image-missing-alt",
        Explanation {
            meaning: "Hay imágenes en la página sin atributo `alt`, el texto que las describe a \
                quien no puede verlas. Un `alt` vacío (`alt=\"\"`) es correcto en las imágenes \
                decorativas y no aparece aquí.",
            why: "Quien usa un lector de pantalla no sabe qué muestra la imagen, o escucha el \
                nombre del archivo. Los buscadores también usan este texto para entenderla.",
            fix: "Describe en pocas palabras lo que muestra cada imagen. Si solo es decorativa, \
                ponle un `alt=\"\"` vacío para que los lectores de pantalla se la salten.",
        },
    ),
    (
        "missing-lang",
        Explanation {
            meaning: "La página no dice en qué idioma está: la etiqueta `<html>` no tiene \
                atributo `lang`, o lo tiene vacío.",
            why: "Los lectores de pantalla lo usan para pronunciar bien el texto, y los \
                navegadores, para ofrecer la traducción. Importa más por accesibilidad que por \
                SEO, porque los buscadores suelen deducir el idioma del propio texto.",
            fix: "Añade a la etiqueta el idioma de la página, por ejemplo `<html lang=\"es\">` si \
                está en español. En la mayoría de las webs es un solo cambio en la plantilla.",
        },
    ),
    (
        "missing-viewport",
        Explanation {
            meaning: "La página no tiene la etiqueta viewport, la que indica a los móviles que la \
                ajusten a su pantalla.",
            why: "Sin ella, el móvil dibuja la página como si fuera para un ordenador y la \
                encoge, así que el texto queda demasiado pequeño para leerlo. Google usa la \
                versión móvil de las webs para sus resultados.",
            fix: "Añade `<meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">` \
                al `<head>`, normalmente en la plantilla. Después, revisa la página en un móvil, \
                porque quizá también haya que adaptar el diseño.",
        },
    ),
    (
        "title-too-long",
        Explanation {
            meaning: "El title de la página tiene más de 60 caracteres.",
            why: "En los resultados de búsqueda hay poco sitio y un title largo suele salir \
                cortado, así que puede que el final no se vea. El punto exacto depende del ancho \
                de las letras y de la pantalla.",
            fix: "Pon lo importante al principio. Si lo que se corta hace falta para entender el \
                title, acórtalo. Si solo es el nombre de la web, puedes dejarlo.",
        },
    ),
    (
        "title-too-short",
        Explanation {
            meaning: "El title de la página tiene menos de 20 caracteres.",
            why: "Un title como «Inicio» o «Servicios» no le dice a quien lo ve en los resultados \
                de búsqueda qué va a encontrar ni de quién es la página.",
            fix: "Añade lo que hace única a la página: el producto, el tema, el lugar o el nombre \
                del negocio. Si el title ya se entiende, puedes dejarlo.",
        },
    ),
    (
        "description-too-long",
        Explanation {
            meaning: "La meta description de la página tiene más de 160 caracteres.",
            why: "En los resultados de búsqueda, las largas suelen salir cortadas, a menudo a \
                mitad de frase.",
            fix: "Cuenta lo más importante en los primeros 160 caracteres. Lo que venga después \
                no hace daño, pero quizá no se vea.",
        },
    ),
    (
        "description-too-short",
        Explanation {
            meaning: "La meta description de la página tiene menos de 70 caracteres.",
            why: "Queda sitio para contar más, y los buscadores pueden cambiar una tan corta por \
                un texto de la página.",
            fix: "Aprovecha el espacio para decir qué hay en la página y por qué le sirve a quien \
                la visita.",
        },
    ),
    (
        "multiple-h1",
        Explanation {
            meaning: "La página tiene más de un encabezado principal (`<h1>`) con texto.",
            why: "Está permitido y los buscadores saben interpretarlo. Pero si varios encabezados \
                dicen ser el principal, cuesta más saber de qué trata la página, sobre todo con \
                un lector de pantalla.",
            fix: "Deja un `<h1>` para el tema de la página y convierte los demás en `<h2>`. Si la \
                página está organizada así a propósito, puedes dejarla como está.",
        },
    ),
    (
        "missing-canonical",
        Explanation {
            meaning: "El HTML de la página no tiene canonical, la etiqueta que señala la versión \
                principal de una página. Si el canonical se envía en una cabecera HTTP, no se \
                detecta.",
            why: "Una misma página se suele poder abrir desde varias direcciones, por ejemplo con \
                parámetros de seguimiento al final. Sin canonical, son los buscadores quienes \
                deciden cuál es la principal.",
            fix: "Añade al `<head>` un `<link rel=\"canonical\">` con la URL completa y limpia de \
                la propia página. La mayoría de los CMS y de los plugins de SEO pueden ponerlo en \
                todas las páginas.",
        },
    ),
    (
        "canonicalised",
        Explanation {
            meaning: "El canonical de la página señala otra URL como versión principal. Cuenta \
                cualquier diferencia: una barra final, `www` o `http://` en lugar de `https://`.",
            why: "La página pide a los buscadores que muestren la otra URL en su lugar. Es lo \
                correcto en versiones filtradas, ordenadas o con parámetros de seguimiento, y un \
                problema si es esta la que debería aparecer en los resultados.",
            fix: "Comprueba que cada una de estas páginas debe ceder el sitio a la otra. Si la \
                versión principal es esta, cambia su canonical a su propia URL, escrita \
                exactamente como aparece aquí.",
        },
    ),
    (
        "noindex",
        Explanation {
            meaning: "La página pide a los buscadores que no la muestren en sus resultados, con \
                una etiqueta meta robots o una cabecera `X-Robots-Tag`.",
            why: "Es lo correcto en un carrito, en un buscador interno o en una página de \
                agradecimiento. En una página que la gente debería poder encontrar, es un error \
                que la deja fuera de los resultados.",
            fix: "Repasa la lista. Si alguna página debe aparecer en los resultados, quítale el \
                noindex. Las demás pueden quedarse como están.",
        },
    ),
    (
        "blocked-by-robots",
        Explanation {
            meaning: "Esta web enlaza a esta URL, pero su robots.txt no deja que el rastreador la \
                visite, así que no se ha pedido. Si el propio robots.txt responde con un error \
                5xx, todas las URL cuentan como bloqueadas.",
            why: "Bloquear sirve para las zonas que no aportan nada en buscadores, como el \
                carrito. Pero no garantiza que la URL quede fuera de los resultados: puede \
                aparecer, sin descripción, si otras páginas la enlazan.",
            fix: "Comprueba que cada bloqueo es intencionado y quita del robots.txt la regla que \
                no lo sea. Para que una página no salga en los resultados, deja que los \
                buscadores la visiten y ponle un noindex: si no pueden abrirla, no lo ven.",
        },
    ),
    (
        "not-in-sitemap",
        Explanation {
            meaning: "La página puede aparecer en los resultados de búsqueda, pero no está en el \
                sitemap.",
            why: "Los buscadores pueden encontrarla igualmente por los enlaces. El sitemap les \
                ayuda a descubrirla antes y a enterarse de cuándo cambia.",
            fix: "Añade la página al sitemap, o haz que el sitemap se genere solo para que esté \
                siempre completo. Si la página no debe aparecer en los resultados, ponle un \
                noindex.",
        },
    ),
    (
        "slow-response",
        Explanation {
            meaning: "El servidor tardó más de 2 segundos en empezar a responder cuando el \
                rastreador pidió esta página.",
            why: "Durante ese tiempo, quien visita la página no ve nada. Además, si el servidor \
                es lento, los buscadores visitan menos páginas.",
            fix: "Es una sola medición, y el propio rastreo carga un poco el servidor: primero \
                repítelo con un `--concurrency` más bajo. Si la página sigue siendo lenta, quien \
                lleve el servidor debería revisar la caché, las consultas a la base de datos y la \
                carga.",
        },
    ),
    (
        "deep-page",
        Explanation {
            meaning: "El camino más corto desde la página de inicio hasta esta tiene más de 4 \
                clics.",
            why: "Poca gente llega tan lejos, y los buscadores suelen visitar menos las páginas \
                alejadas y darles menos importancia.",
            fix: "Si la página importa, enlázala desde otra más cercana al inicio: una categoría, \
                una guía o una lista de páginas relacionadas. La causa habitual es un listado \
                largo repartido en muchas páginas.",
        },
    ),
    (
        "no-sitemap",
        Explanation {
            meaning: "No se ha podido leer ningún sitemap XML. El rastreador prueba las \
                direcciones que indica el robots.txt o, si no hay ninguna, `/sitemap.xml`.",
            why: "Los buscadores pueden encontrar las páginas siguiendo enlaces, pero el sitemap \
                les ayuda a descubrir las nuevas y las que tienen pocos enlaces.",
            fix: "Genera un sitemap con las páginas que deben aparecer en los resultados de \
                búsqueda y añade al robots.txt una línea `Sitemap:` con su dirección completa. Si \
                ya tienes uno, comprueba que la dirección del robots.txt es correcta y que \
                responde 200.",
        },
    ),
    (
        "no-robots-txt",
        Explanation {
            meaning: "La web no tiene robots.txt: al pedir `/robots.txt` responde con un error \
                4xx, como un 404.",
            why: "Por sí solo no es un problema: significa que los rastreadores pueden visitarlo \
                todo. Pero es el sitio habitual para decir dónde está el sitemap y para \
                mantenerlos lejos de las zonas que no aportan nada en buscadores.",
            fix: "Publica un archivo de texto en `/robots.txt` con una línea `Sitemap:` y solo \
                los bloqueos que necesites. Sin ninguna regla `Disallow:`, todo queda abierto.",
        },
    ),
];
