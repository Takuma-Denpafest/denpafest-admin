import { createFileRoute } from "@tanstack/react-router";
import { StatusView } from "../status/StatusView";

export const Route = createFileRoute("/")({ component: StatusView });
