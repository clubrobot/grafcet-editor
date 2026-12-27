# Grafcet DSL

Cet crate fournit des fonctions pour importer des fichier GDL (Grafcet Description Language) et construire un objet `Grafcet` représentant le graphe décrit dans le fichier. Il fournit également des fonctions pour exporter un objet `Grafcet` vers une représentation GDL.

# GDL (Grafcet Description Language)

Ce langage est spécifié par le Club Robot INSA Rennes pour décrire les graphes utilisés pour modéliser le comportements de ses systèmes. Il est basé sur une syntaxe simple et lisible, permettant de définir les étapes, transitions, actions et conditions d'un graphe de manière structurée.

```
graphe-description-language-version 1
_metadata:
initial = a1;
_condition_symbols:
T1 = {some}
T2= {
condition}
T3={func
tion}
_action_symbols:
A1 = {action}
A2 = {
action2}
A3 = {acti
on3}
_transitions:
t1 = T1; t2 = T2;
t3 = T3;
_steps:
a1 = A1; a2 = A2;
a3 = A3;
_relations:
a1 -> t1; t1 -> a2; a2 -> t2; t2 -> a3; a3 -> t3; t3 -> a1;
```

Il commence d'abord par une ligne indiquant la version du langage, suivie d'une succession de section, chacune commençant par un nom spécifiques suivi d'un contenu. Voici les différentes sections :

## _metadata

Elle contient des informations sur le graphe, pour le moment seule l'étape initiale y est spécifiée

## _condition_symbols

Cette section contient les divers symboles associés aux conditions des transitions. Ce sont des chaînes de caractères correspondant au corps d'une fonction C++ qui sera appelée pour évaluer la condition. Chaque symbole est associé à un identifiant unique.

## _action_symbols
Cette section contient les divers symboles associés aux actions des étapes. Ce sont des chaînes de caractères correspondant au corps d'une fonction C++ qui sera appelée pour exécuter l'action. Chaque symbole est associé à un identifiant unique.

## _transitions
Cette section contient les diverses transitions du graphe. Chaque transition est associée à un symbole de condition et possède un identifiant unique.

## _steps
Cette section contient les diverses étapes du graphe. Chaque étape est associée à un symbole d'action et possède un identifiant unique.

## _relations
Cette section contient les relations entre les étapes et les transitions du graphe. Chaque relation est représentée par une flèche allant d'un identifiant de noeud vers un autre. À noter que les relations sont unidirectionnelles. Le parser 