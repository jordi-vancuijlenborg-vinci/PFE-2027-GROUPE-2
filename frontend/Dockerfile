# ---- Build de la version web (React Native Web via Expo) ----
FROM node:22-alpine AS build
WORKDIR /app
COPY . .
# expo install --fix aligne toutes les dépendances sur la version du SDK Expo
RUN npm install && npx expo install --fix
ARG EXPO_PUBLIC_API_URL=/api
ENV EXPO_PUBLIC_API_URL=$EXPO_PUBLIC_API_URL
RUN npx expo export --platform web

# ---- Serveur statique + reverse proxy vers l'API ----
FROM nginx:alpine
COPY nginx.conf /etc/nginx/conf.d/default.conf
COPY --from=build /app/dist /usr/share/nginx/html
EXPOSE 80
