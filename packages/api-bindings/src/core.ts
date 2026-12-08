import {
  type ServerOriginatedMessage,
  type ClientOriginatedMessage,
  ClientOriginatedMessageSchema,
  ServerOriginatedMessageSchema,
} from "@beluga/proto/bridge";
import { create, fromJson, toJson } from "@bufbuild/protobuf";

type ShouldKeepListening = boolean;

export type APIResponseHandler = (
  response: ServerOriginatedMessage["submessage"],
) => ShouldKeepListening | void;

let messageId = 0;
const handlers: Record<string, APIResponseHandler> = {};

export function setHandlerForId(handler: APIResponseHandler, id: string) {
  handlers[id] = handler;
}

export const receivedMessage = (response: ServerOriginatedMessage): void => {
  if (response.id === undefined) {
    return;
  }

  const id = response.id.toString();
  const handler = handlers[id];
  if (!handler) {
    return;
  }

  if (!handler(response.submessage)) {
    delete handlers[id];
  }
};

export function sendMessage(
  submessage: ClientOriginatedMessage["submessage"],
  handler?: APIResponseHandler,
) {
  const request = create(ClientOriginatedMessageSchema, {
    id: BigInt((messageId += 1)),
    submessage,
  });

  if (handler && request.id !== undefined) {
    setHandlerForId(handler, request.id.toString());
  }

  const send = window.belugaRequest;
  if (!send) {
    receivedMessage(create(ServerOriginatedMessageSchema, {
      id: request.id,
      submessage: { case: "error", value: "Beluga 应用连接尚未就绪。" },
    }));
    return;
  }

  send(toJson(ClientOriginatedMessageSchema, request)).then((response) => {
    receivedMessage(fromJson(ServerOriginatedMessageSchema, response as Parameters<typeof fromJson>[1]));
  }).catch((error) => {
    receivedMessage(create(ServerOriginatedMessageSchema, {
      id: request.id,
      submessage: { case: "error", value: String(error) },
    }));
  });
}
