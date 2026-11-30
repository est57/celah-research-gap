// Projects: one database each. Every call resolves to the updated project list.
import { call } from "./api";

export interface ProjectInfo {
  id: string;
  name: string;
  documents: number;
  current: boolean;
}

export const listProjects = () => call<ProjectInfo[]>("list_projects");
export const createProject = (name: string) => call<ProjectInfo[]>("create_project", { name });
export const renameProject = (id: string, name: string) => call<ProjectInfo[]>("rename_project", { id, name });
export const deleteProject = (id: string) => call<ProjectInfo[]>("delete_project", { id });
/** Saves a project as a .celah file through the native dialog; null when cancelled. */
export const exportProject = (id: string) => call<string | null>("export_project", { id });
/** Adds a project from a .celah file; null when cancelled. */
export const importProject = () => call<ProjectInfo[] | null>("import_project");
/** Opens another project; every screen should reload afterwards. */
export const switchProject = (id: string) => call<ProjectInfo[]>("switch_project", { id });
