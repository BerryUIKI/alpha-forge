// Static asset module declarations.
//
// Vite turns an imported image into a URL string. There is no `vite/client`
// reference in this project (the tsconfig has no `types` entry and the app does
// not depend on @types/node), so the asset modules are declared here.

declare module "*.svg" {
  const src: string;
  export default src;
}

declare module "*.png" {
  const src: string;
  export default src;
}
