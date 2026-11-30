import { useEffect, useState } from "react";
import { isDesktop } from "../lib/api";
import { createProject, deleteProject, exportProject, importProject, listProjects, renameProject, switchProject, type ProjectInfo } from "../lib/apiProjects";
import { t } from "../i18n";

const PREVIEW: ProjectInfo[] = [{ id: "utama", name: "Proyek utama", documents: 0, current: true }];

/** Project list and actions; `onSwitched` runs after another project was opened. */
export function useProjects(onSwitched: () => void) {
  const [projects, setProjects] = useState<ProjectInfo[]>(PREVIEW);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [note, setNote] = useState<string | null>(null);

  useEffect(() => {
    if (isDesktop()) listProjects().then(setProjects).catch(() => undefined);
  }, []);

  const run = async (task: () => Promise<ProjectInfo[]>, after?: () => void) => {
    if (!isDesktop()) return false;
    setBusy(true);
    setError(null);
    setNote(null);
    try {
      setProjects(await task());
      after?.();
      return true;
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err));
      return false;
    } finally {
      setBusy(false);
    }
  };

  /** Export and import open native dialogs; a cancel leaves everything as it was. */
  const exportFile = (id: string) => run(async () => {
    const file = await exportProject(id);
    if (file) setNote(t("Disimpan sebagai {file}", { file }));
    return projects;
  });
  const importFile = () => run(async () => {
    const list = await importProject();
    if (list) setNote(t("Proyek ditambahkan. Buka dari daftar di atas."));
    return list ?? projects;
  });

  return {
    projects,
    note,
    exportFile,
    importFile,
    current: projects.find((p) => p.current) ?? projects[0],
    busy,
    error,
    refresh: () => run(listProjects),
    create: (name: string) => run(() => createProject(name)),
    rename: (id: string, name: string) => run(() => renameProject(id, name)),
    /** Deleting the open project opens another one, so screens reload as after a switch. */
    remove: (id: string, current: boolean) => run(() => deleteProject(id), current ? onSwitched : undefined),
    open: (id: string) => run(() => switchProject(id), onSwitched),
  };
}
