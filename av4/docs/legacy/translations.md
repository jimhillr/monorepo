# The invoice in other languages

Release 5.12.8 can print a customer's invoice in Spanish, French or the
representative's own words ("Custom"). Each customer has a language
(`English` to start with) and a gender, and Options has a Language tab
("Invoice Langage Options", the original's spelling) where the words can <!-- spellchecker:disable-line -->
be changed.

The words are rows of the `Translations` table
([layout 18](layout-18.md)): a language, a key, what the words are for,
the words for a woman customer, and the words for a man where they
differ. A new database gets 55 rows for each of the three languages. The
port's copy is
[`core/src/db/translations.sql`](../../core/src/db/translations.sql),
read from the program. The Spanish and French are the original's,
mistakes included: an honest port prints what the original printed.

Keys 47 to 50 are not used. Key 1 is not a word but the date's format.
English is not in the table: an English invoice uses the program's own
words and the messages in Options.

<!-- spellchecker:off -->

| Key | For | Spanish | French | Custom |
| --- | --- | --- | --- | --- |
| 1 | DateFormat | mm/dd/yyyy | yyyy/mm/dd | yyyy/mm/dd |
| 2 | Unavailable Message | No es disponible | Non disponible | Unavailable Message |
| 3 | Substitution Message | Sustitución | Substitution | Substitution Message |
| 4 | BackOrder/Short Message | Para atrás | Commande en Attente | BackOrder/Short Message |
| 5 | Special Charge/Credit Message | Tarifa Especial | Crédit/Frais Spéciale | Special Charge/Credit Message |
| 6 | Order Title 1 | Orden titulo 1 | Titre de la Commande 1 | Order Title 1 |
| 7 | Order Title 2 | Orden titulo 2 | Titre de la Commande 2 | Order Title 2 |
| 8 | End Of Order Message | Para finales de mensaje | Fin de la Commande | End Of Order Message |
| 9 | Tax 1 | Impuesto 1 | Taxe de Vente 1 | Tax 1 |
| 10 | Tax 2 | Impuesto 2 | Taxe de Vente 2 | Tax 2 |
| 11 | Extra Charges 1 | Cargos adicionales 1 | Frais Supplémentaire 1 | Extra Charges 1 |
| 12 | Extra Charges 2 | Cargos adicionales 2 | Frais Supplémentaire 2 | Extra Charges 2 |
| 13 | Global Message 1 | Mensaje mundial 1 | Message Globale 1 | Global Message 1 |
| 14 | Global Message 2 | Mensaje mundial 2 | Message Globale 2 | Global Message 2 |
| 15 | Global Message 3 | Mensaje mundial 3 | Message Globale 3 | Global Message 3 |
| 16 | Global Message 4 | Mensaje mundial 4 | Message Globale 4 | Global Message 4 |
| 17 | Global Message 5 | Mensaje mundial 5 | Message Globale 5 | Global Message 5 |
| 18 | Email Subject | e-mail tema | sujet | Email Subject |
| 19 | Email Body | e-mail cuerpo | corps du message | Email Body |
| 20 | Customer | Cliente | Numéro de la cliente (for a man: Numéro du client) | Customer |
| 21 | Area | Area | Region | Area |
| 22 | Page | Pagina | Page | Page |
| 23 | Product # | Numero de producto | # de Produit | Product # |
| 24 | Product | Producto | Produit | Product |
| 25 | Qty | Cantidad | Qté | Qty |
| 26 | Price | Precio | Prix | Price |
| 27 | Total | Total | Montant | Total |
| 28 | Sub Total | Subtotal | Montant Partiel | Sub Total |
| 29 | Processing Charge | procesamiento de cargo | Frais de traitement | Processing Charge |
| 30 | Helper Discount | ayudante de discuento | Escompte d'assistance | Helper Discount |
| 31 | Grand Total | Total | Total | Grand Total |
| 32 | Previous Campaign Balance | equilibrio anterior de campaña | Solde de la Compagne Précédant | Previous Campaign Balance |
| 33 | Combined Campaign Balance | equilibrio combinado de campaña | Solde des Compagnes | Combined Campaign Balance |
| 34 | Total Item Count | conde total de artículo | Nombre d'articles | Total Item Count |
| 35 | Brochure Count | conde de folleto | quantité de brochures | Brochure Count |
| 36 | Campaign | campaña | Campagne | Campaign |
| 37 | Customer Number | número de cliente | Numéro de la Cliente (for a man: Numéro du Client) | Customer Number |
| 38 | Saved | guardado | Sauvegarder | Saved |
| 39 | Off Regular Price Of | del precio regular de | Rabais sur le Prix Régulier de | Off Regular Price Of |
| 40 | Line Item Discounts | el artículo de la línea descuenta | Escomptes de la Ligne | Line Item Discounts |
| 41 | Special Discounts | descuenta especial | Escompte Spéciale | Special Discounts |
| 42 | Total Savings | ahorros totales | Rabais Total | Total Savings |
| 43 | Payment | pago | Paiement | Payment |
| 44 | Balance Due | saldo debido | Solde Dû | Balance Due |
| 45 | Paid In Full | pagado en su totalidad | Payé en Totalité | Paid In Full |
| 46 | Credit Due | debido crédito | Crédit Dû | Credit Due |
| 51 | Points Message 1 | puntos mensaje 1 | Message Points 1 | Points Message 1 |
| 52 | Points Message 2 | puntos mensaje 2 | Message Points 2 | Points Message 2 |
| 53 | Points Message 3 | puntos mensaje 3 | Message Points 3 | Points Message 3 |
| 54 | Points Message 4 | puntos mensaje 4 | Message Points 4 | Points Message 4 |
| 55 | Points Message 5 | puntos mensaje 5 | Message Points 5 | Points Message 5 |
| 56 | Points Message 6 | puntos mensaje 6 | Message Points 6 | Points Message 6 |
| 57 | Points Message 7 | puntos mensaje 7 | Message Points 7 | Points Message 7 |
| 58 | Points Message 8 | puntos mensaje 8 | Message Points 8 | Points Message 8 |
| 59 | Points Message 9 | puntos mensaje 9 | Message Points 9 | Points Message 9 |

<!-- spellchecker:on -->
