import { Banner } from './components/Banner';
import { Workbench } from './components/Workbench';
import { useTheme } from './state/useTheme';
import { useWorkspace } from './state/useWorkspace';

export function App() {
  const workspace = useWorkspace();
  const [theme, setTheme] = useTheme();
  const { snapshot, error } = workspace;

  if (!snapshot) {
    return error ? (
      <Banner
        error={error}
        onReload={workspace.reload}
        onKeepMine={workspace.keepMine}
        onDismiss={workspace.reload}
      />
    ) : null;
  }

  return <Workbench snapshot={snapshot} workspace={workspace} theme={theme} onTheme={setTheme} />;
}
