# Kineline — starter

Squelette minimal : **Rust** (Axum + SQLx) · **React Native** (Expo) · **PostgreSQL**, branchés ensemble.
Pas de logique métier : seulement une route `/api/health` qui prouve que Frontend → Backend → DB communiquent.

## Lancer tout (Docker)

```bash
docker compose up --build
```

- App web : http://localhost:3000 → doit afficher « API : ok · Base de données : ok »
- API : http://localhost:8080/api/health
- PostgreSQL : `localhost:5432` (user / mot de passe / base : `kineline`)

Remettre la base à zéro : `docker compose down -v`

## Développer en local

```bash
# 1. Base de données
docker compose up db

# 2. Backend
cd backend && cp .env.example .env && cargo run

# 3. Frontend
cd frontend && cp .env.example .env
npm install
npx expo install --fix   # aligne les versions sur le SDK Expo (une fois)
npx expo start           # w = navigateur, a = Android, QR code = Expo Go
```

Sur un vrai téléphone, mettre l'IP du PC dans `frontend/.env` :
`EXPO_PUBLIC_API_URL=http://192.168.x.x:8080/api`

## Structure

```
backend/
  src/main.rs            # serveur + connexion DB + route /api/health
  migrations/0001_init.sql  # schéma SQL (à définir en groupe)
frontend/
  App.tsx                # écran de test qui appelle /api/health
compose.yaml             # db + backend + frontend (web via nginx)
```

## Où ajouter quoi

- **Tables** : nouveau fichier `backend/migrations/0002_xxx.sql` (joué automatiquement au démarrage)
- **Routes** : dans `backend/src/main.rs`, sur le routeur `api` (à découper en modules quand ça grossit)
- **Écrans** : à partir de `frontend/App.tsx`
