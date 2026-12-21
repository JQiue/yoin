interface RuntimeOptions {
  containerId: string;
  api_base?: string;
  admin_url?: string;
}

export type Option = RuntimeOptions & {
  site_id: number;
};
