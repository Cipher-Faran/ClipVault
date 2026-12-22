export type SmartFolderId =
  | "all"
  | "email"
  | "url"
  | "code"
  | "pinned"
  | "vault";

export interface ClipItem {
  id: number;
  content: string;
  category:
    | "email"
    | "url"
    | "code"
    | "secret"
    | "color"
    | "image"
    | "file"
    | "text"
    | string;
  clip_type: "text" | "image" | "file" | string;
  metadata: string | null;
  tags: string[];
  is_pinned: boolean;
  is_vault: boolean;
  is_encrypted: boolean;
  burn_after_paste: boolean;
  ttl_seconds: number | null;
  expires_at: string | null;
  created_at: string;
  updated_at: string;
}

export interface FolderCounts {
  all: number;
  email: number;
  url: number;
  code: number;
  secret: number;
  pinned: number;
  vault: number;
}
