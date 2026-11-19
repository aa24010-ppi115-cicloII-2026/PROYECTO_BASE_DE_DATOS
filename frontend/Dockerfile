FROM node:24.21.0-bookworm-slim AS build
WORKDIR /app
COPY package.json package-lock.json ./
RUN PLAYWRIGHT_SKIP_BROWSER_DOWNLOAD=1 npm ci --ignore-scripts
COPY tsconfig.json index.html ./
COPY scripts/build.mjs ./scripts/build.mjs
COPY src ./src
COPY assets ./assets
RUN npm run build

FROM node:24.21.0-bookworm-slim
ENV NODE_ENV=production FRONTEND_HOST=0.0.0.0 FRONTEND_PORT=4173 API_BASE_URL=http://api:3000
WORKDIR /app
COPY --from=build --chown=node:node /app/dist ./dist
COPY --chown=node:node server.mjs ./server.mjs
USER node
EXPOSE 4173
CMD ["node", "server.mjs"]
