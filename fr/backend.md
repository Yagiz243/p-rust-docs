---
title: "Faire le backend"
slug: backend
description: "Fais le backend de ton application P-Rust : un programme à part qui reçoit et rend du JSON."
---

Le backend est un programme à part, sur un serveur. Il peut être écrit en Rust, en Node.js, en PHP ou autre : il doit
seulement recevoir et rendre du JSON.

[`notes`](https://github.com/Yagiz243/p-rust-examples/tree/main/notes) est un exemple complet, avec comptes et notes. Lance le serveur dans un terminal :

```
cargo run -p notes-server
```

et l'application dans un autre :

```
cd notes/app
p-rust run web
```

Voici ce que ce serveur sait faire. Le même contrat peut être écrit dans n'importe quel langage :

| Requête | Envoie | Reçoit |
|---|---|---|
| `POST /sign-up` | `{"name", "password"}` | `{"name", "token"}` |
| `POST /sign-in` | `{"name", "password"}` | `{"name", "token"}` |
| `POST /sign-out` | le jeton | rien |
| `GET /notes` | le jeton | `[{"id", "text"}]` |
| `POST /notes` | le jeton, `{"text"}` | `{"id", "text"}` |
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
