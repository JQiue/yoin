export interface RuntimeOptions {
  containerId: string;
  api_base?: string;
  admin_url?: string;
}

export interface AppConfig extends RuntimeOptions {
  site_id?: number;
}
