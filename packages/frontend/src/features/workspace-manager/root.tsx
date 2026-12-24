import type { WorkspaceV2 } from "@darkwrite/common";
import { WorkspaceManagerAPIClient } from "@/api/api-client";
import { Button } from "@/components/ui";

const WorkspaceItem = ({ workspace }: { workspace: WorkspaceV2 }) => {
  return (
    <div className="grow py-2 pl-3 pr-2 flex hover:hover-default rounded-lg items-center">
      <div className="flex flex-col gap-1">
        <div>{workspace.name}</div>
        <div className="type-ui-small-oneline text-muted-foreground">
          {workspace.path}
        </div>
      </div>
    </div>
  );
};

const mock: WorkspaceV2[] = [
  { name: "My workspace", path: "/Users/burak/Documents/My workspace" },
  { name: "Project work", path: "/Users/burak/Documents/Project work" },
  { name: "Academic", path: "/Users/burak/Documents/Academic" },
];

export const WorkspaceManagerRoot = () => (
  <div className="fixed inset-0 flex justify-center items-center p-10">
    <div className="h-12 left-0 right-0 fixed titlebar top-0"></div>
    <div className="flex flex-col items-center w-full max-w-120">
      <img
        alt="Darkwrite Logo"
        src="darkwrite_icon.svg"
        className="size-16 drop-shadow-2xl titlebar"
        draggable={false}
      />
      <div className="h-3"></div>
      <h1>Darkwrite</h1>
      <div className="h-1"></div>
      <span className="type-ui-small-oneline text-muted-foreground">
        2.0.0-beta.1
      </span>
      <div className="h-10"></div>

      <div className="flex-col flex w-full">
        <div className="flex py-2 gap-2 w-full justify-between items-center border-b">
          <div className="flex-col flex gap-1 grow">
            <div>Create a new workspace</div>
            <div className="type-ui-small text-muted-foreground">
              Choose a folder (like Documents). We'll create a workspace under
              it for you.
            </div>
          </div>
          <Button size={"sm"} className="shrink-0 min-w-18 h-fit">
            Create
          </Button>
        </div>

        <div className="flex py-2 gap-2 w-full justify-between items-center border-b">
          <div className="flex-col flex gap-1 grow">
            <div>Open folder as workspace</div>
            <div className="type-ui-small text-muted-foreground">
              Choose a folder with your work files. We'll open it as a
              workspace.
            </div>
          </div>
          <Button
            size={"sm"}
            variant={"secondary"}
            className="shrink-0 min-w-18 h-fit"
            onClick={() => {
              WorkspaceManagerAPIClient.openWorkspaceWithFolderChooser();
            }}
          >
            Open
          </Button>
        </div>
      </div>

      <div className="h-8"></div>

      <div className="flex flex-col w-full bg-view-2 rounded-lg">
        {mock.map((w) => (
          <WorkspaceItem workspace={w} />
        ))}
      </div>
    </div>
  </div>
);
