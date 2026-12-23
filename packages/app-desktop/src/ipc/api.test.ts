import { okAsync } from "neverthrow";
import { buildPreloadObject } from "./api";
import { handler } from "./ipc-handler";

it(buildPreloadObject.name, () => {
  const original = {
    note: {
      get: handler(() => okAsync()),
      save: handler(() => okAsync()),
      content: {
        get: handler(() => okAsync()),
        save: handler(() => okAsync()),
      },
    },
    workspace: {
      getWorkspace: handler(() => okAsync()),
    },
  };

  const expected = {
    note: {
      get: true,
      save: true,
      content: {
        get: true,
        save: true,
      },
    },
    workspace: {
      getWorkspace: true,
    },
  };

  expect(buildPreloadObject(original)).toStrictEqual(expected);
});
