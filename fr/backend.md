---
title: "Faire le backend"
slug: backend
---

Le backend est un programme à part, sur un serveur. Il peut être écrit en Rust, en Node.js, en PHP ou autre : il doit
seulement recevoir et rendre du JSON.

[`notes`](https://github.com/Yagiz243/p-rust-examples/tree/main/notes) est un exemple complet, avec comptes et notes. Lance le serveur dans un terminal :

```
cargo run -p carnet-serveur
```

et l'application dans un autre :

```
cd notes/app
p-rust run web
```

Voici ce que ce serveur sait faire. Le même contrat peut être écrit dans n'importe quel langage :

| Requête | Envoie | Reçoit |
|---|---|---|
| `POST /inscription` | `{"nom", "mot_de_passe"}` | `{"nom", "jeton"}` |
| `POST /connexion` | `{"nom", "mot_de_passe"}` | `{"nom", "jeton"}` |
| `POST /deconnexion` | le jeton | rien |
| `GET /notes` | le jeton | `[{"id", "texte"}]` |
| `POST /notes` | le jeton, `{"texte"}` | `{"id", "texte"}` |
| `DELETE /notes/{id}` | le jeton | rien |

Avec Rust des deux côtés, l'application et le serveur partagent leurs types (`notes/types`) : si tu changes
un champ, le compilateur montre tout ce qu'il faut corriger.

**Avant de mettre un serveur en ligne :**

- utilise HTTPS : les applications Android de P-Rust refusent HTTP, sauf vers ton ordinateur pendant le développement
- garde les mots de passe hachés, comme dans l'exemple, jamais en clair
- limite le nombre d'essais de connexion : l'exemple ne le fait pas
- vérifie sur le serveur à qui appartient chaque donnée
- ne mets aucune clé secrète dans l'application, car on peut la lire dans l'APK
- fais des sauvegardes de la base
