# Grafcet CLI

Un outil en ligne de commande pour travailler avec des fichiers GDL (Grafcet Description Language). Il permet d'importer des fichiers GDL, de générer du code C++ à partir d'un objet `Grafcet`, et de valider la structure d'un graphe Grafcet.

commandes disponibles :
- `GDL inspect <fichier>` : Inspecte un fichier GDL (ou - pour stdin) et affiche l'AST généré.
- `GDL print <fichier>` : Affiche le graphe issue du fichier GDL (ou - pour stdin) sous forme de texte.
- `compile <input> [-o <output>]` : Compile un fichier GDL (ou - pour stdin) et génère le code C++ correspondant dans le fichier de sortie spécifié (ou le nom du fichier d'entrée avec .cpp à la fin si non spécifié).
- `validate <input>` : Valide un fichier GDL (ou - pour stdin) et affiche les erreurs de validation si le graphe n'est pas valide.
- `help` : Affiche l'aide pour les commandes disponibles.