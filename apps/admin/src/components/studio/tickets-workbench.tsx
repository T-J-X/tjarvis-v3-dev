"use client";

import { useMemo, useState } from "react";
import {
  AlertTriangleIcon,
  CheckCircle2Icon,
  FileTextIcon,
  PlusIcon,
  PowerIcon,
  PowerOffIcon,
  SaveIcon,
  SendIcon,
  TicketIcon,
} from "lucide-react";
import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { ToastBridge } from "@/components/shared/toast-bridge";

import type { AdminSession } from "@/lib/admin-auth";
import type { AdminOverview } from "@/lib/admin-types";
import { Accordion, AccordionContent, AccordionItem, AccordionTrigger } from "@/components/ui/accordion";
import { Alert, AlertDescription, AlertTitle } from "@/components/ui/alert";
import { Button } from "@/components/ui/button";
import { Empty, EmptyDescription, EmptyHeader, EmptyMedia, EmptyTitle } from "@/components/ui/empty";
import { Field, FieldDescription, FieldGroup, FieldLabel, FieldLegend, FieldSet } from "@/components/ui/field";
import { Input } from "@/components/ui/input";
import {
  Select,
  SelectContent,
  SelectGroup,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@/components/ui/select";
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from "@/components/ui/table";
import { Textarea } from "@/components/ui/textarea";
import { ToggleGroup, ToggleGroupItem } from "@/components/ui/toggle-group";
import { cn } from "@/lib/utils";
import { StatusIcon, StatusPill, recordStatusLabel, type ReadinessState } from "@/components/shared/status";
import { StudioLifecyclePreview, StudioWorkflowStrip } from "@/components/studio/studio-workflow";

import styles from "./studio-workbench.module.css";

type ApiResult<T> = {
  ok: boolean;
  status: number;
  payload: T | null;
  error?: string;
};

type DiscordChannelRecord = {
  channel_id: string;
  name: string | null;
  kind: string;
  bot_can_view: boolean;
  bot_can_send_messages: boolean;
  bot_can_manage_webhooks: boolean;
  last_error: string | null;
};

type DiscordRoleRecord = {
  role_id: string;
  name: string | null;
  position: number | null;
  is_deleted: boolean;
};

type TicketCategoryConfig = {
  transcripts_enabled?: boolean;
  priority_enabled?: boolean;
  anonymous_allowed?: boolean;
  auto_close_enabled?: boolean;
  auto_close_hours?: number;
  staff_role_id?: string | null;
  opening_prompt?: string;
};

type TicketCategoryRecord = {
  id: string;
  guild_id: string;
  name: string;
  config: TicketCategoryConfig;
  enabled: boolean;
  created_at: string;
  updated_at: string;
};

type TicketRecord = {
  id: string;
  ticket_category_id?: string | null;
  guild_id: string;
  opener_user_id: string;
  channel_id?: string | null;
  status: string;
  subject?: string | null;
  created_at: string;
  updated_at: string;
};

type FormRecord = {
  id: string;
  guild_id: string;
  name: string;
  enabled: boolean;
  created_at: string;
  updated_at: string;
};

type FormFieldRecord = {
  id: string;
  form_id: string;
  field_key: string;
  label: string;
  field_kind: string;
  required: boolean;
  position: number;
  created_at: string;
  updated_at: string;
};

type FormView = {
  form: FormRecord;
  fields: FormFieldRecord[];
};

type WebhookDeliveryRecord = {
  id?: string;
  channel_id?: string | null;
  module_key?: string;
  status?: string;
  dry_run?: boolean;
  created_at?: string;
};

type CategoriesPayload = {
  categories?: TicketCategoryRecord[];
};

type TicketsPayload = {
  tickets?: TicketRecord[];
};

type FormsPayload = {
  forms?: FormView[];
};

type DiscordChannelsPayload = {
  channels?: DiscordChannelRecord[];
};

type DiscordRolesPayload = {
  roles?: DiscordRoleRecord[];
};

type WebhookDeliveriesPayload = {
  deliveries?: WebhookDeliveryRecord[];
};

type TicketOpenPayload = {
  ticket?: TicketRecord;
  delivery_id?: string;
  dry_run?: boolean;
  preview?: {
    title?: string;
    content?: string;
  };
};

type FormSubmitPayload = {
  submission?: {
    id?: string;
    form_id?: string;
  };
  dry_run?: boolean;
};

type ActionNotice = {
  state: ReadinessState;
  title: string;
  detail: string;
};

const defaultPrompt = "Tell us what happened, who is affected, and what you need from staff.";

export function TicketsWorkbench({
  overview,
  session,
}: {
  overview: AdminOverview;
  session: AdminSession;
}) {
  const queryClient = useQueryClient();
  const data = useTicketsData(overview.guildId);
  const canWrite = session.authenticated;
  const [selectedCategoryId, setSelectedCategoryId] = useState("");
  const [categoryName, setCategoryName] = useState("Support");
  const [categoryEnabled, setCategoryEnabled] = useState(false);
  const [transcriptsEnabled, setTranscriptsEnabled] = useState(true);
  const [priorityEnabled, setPriorityEnabled] = useState(true);
  const [anonymousAllowed, setAnonymousAllowed] = useState(false);
  const [autoCloseEnabled, setAutoCloseEnabled] = useState(false);
  const [autoCloseHours, setAutoCloseHours] = useState("72");
  const [staffRoleId, setStaffRoleId] = useState("");
  const [openingPrompt, setOpeningPrompt] = useState(defaultPrompt);
  const [openChannelId, setOpenChannelId] = useState("");
  const [openerUserId, setOpenerUserId] = useState(session.user_id ?? "123456789012345678");
  const [ticketSubject, setTicketSubject] = useState("Need help");
  const [ticketSummary, setTicketSummary] = useState("Short support summary for staff.");
  const [selectedFormId, setSelectedFormId] = useState("");
  const [formName, setFormName] = useState("Support intake");
  const [formEnabled, setFormEnabled] = useState(false);
  const [fieldKey, setFieldKey] = useState("issue");
  const [fieldLabel, setFieldLabel] = useState("What do you need help with?");
  const [fieldKind, setFieldKind] = useState("paragraph");
  const [fieldRequired, setFieldRequired] = useState(true);
  const [fieldPosition, setFieldPosition] = useState("0");
  const [formAnswers, setFormAnswers] = useState("{\n  \"issue\": \"I need help with setup.\"\n}");
  const [serverPreview, setServerPreview] = useState("");
  const [notice, setNotice] = useState<ActionNotice | null>(null);

  const activeCategory = selectedCategoryId
    ? data.categories.find((category) => category.id === selectedCategoryId) ?? null
    : null;
  const activeForm = selectedFormId
    ? data.forms.find((form) => form.form.id === selectedFormId) ?? null
    : null;
  const preferredChannelId = preferredTicketChannelId(data.channelOptions);
  const effectiveChannelId = safeChannelId(openChannelId, data.channelOptions, preferredChannelId);
  const effectiveStaffRoleId = safeRoleId(staffRoleId, data.roleOptions, "");
  const previewTitle = serverPreview ? ticketSubject || categoryName : ticketSubject || `New ${categoryName} ticket`;
  const previewContent = serverPreview || buildLocalTicketPreview(categoryName, openerUserId, ticketSubject, ticketSummary);

  function actorPayload() {
    return session.user_id ? { actor_user_id: session.user_id } : {};
  }

  function categoryConfig(): TicketCategoryConfig {
    return {
      transcripts_enabled: transcriptsEnabled,
      priority_enabled: priorityEnabled,
      anonymous_allowed: anonymousAllowed,
      auto_close_enabled: autoCloseEnabled,
      auto_close_hours: Number.parseInt(autoCloseHours, 10) || 72,
      staff_role_id: effectiveStaffRoleId || null,
      opening_prompt: openingPrompt,
    };
  }

  async function refreshTickets() {
    await Promise.all([
      queryClient.invalidateQueries({ queryKey: ["tickets-workbench"] }),
      queryClient.invalidateQueries({ queryKey: ["admin-overview"] }),
    ]);
  }

  function report<T>(title: string, result: ApiResult<T>, successDetail: (payload: T | null) => string) {
    setNotice({
      state: result.ok ? "ready" : result.status === 401 || result.status === 403 ? "needs-proof" : "blocked",
      title: result.ok ? title : `${title} failed`,
      detail: result.ok ? successDetail(result.payload) : result.error ?? `Rust returned HTTP ${result.status}.`,
    });
    if (result.ok) {
      ToastBridge.success(title, { description: successDetail(result.payload) });
    } else {
      ToastBridge.error(title, { description: result.error ?? `Action failed (HTTP ${result.status})` });
    }
  }

  function selectCategory(category: TicketCategoryRecord) {
    const config = category.config ?? {};
    setSelectedCategoryId(category.id);
    setCategoryName(category.name);
    setCategoryEnabled(category.enabled);
    setTranscriptsEnabled(config.transcripts_enabled ?? true);
    setPriorityEnabled(config.priority_enabled ?? true);
    setAnonymousAllowed(config.anonymous_allowed ?? false);
    setAutoCloseEnabled(config.auto_close_enabled ?? false);
    setAutoCloseHours(String(config.auto_close_hours ?? 72));
    setStaffRoleId(config.staff_role_id ?? "");
    setOpeningPrompt(config.opening_prompt ?? defaultPrompt);
    setServerPreview("");
  }

  function newCategoryDraft() {
    setSelectedCategoryId("");
    setCategoryName("Support");
    setCategoryEnabled(false);
    setTranscriptsEnabled(true);
    setPriorityEnabled(true);
    setAnonymousAllowed(false);
    setAutoCloseEnabled(false);
    setAutoCloseHours("72");
    setStaffRoleId("");
    setOpeningPrompt(defaultPrompt);
    setServerPreview("");
  }

  function selectForm(view: FormView) {
    setSelectedFormId(view.form.id);
    setFormName(view.form.name);
    setFormEnabled(view.form.enabled);
    const firstField = view.fields[0];
    if (firstField) {
      setFieldKey(firstField.field_key);
      setFieldLabel(firstField.label);
      setFieldKind(firstField.field_kind);
      setFieldRequired(firstField.required);
      setFieldPosition(String(firstField.position));
      setFormAnswers(JSON.stringify({ [firstField.field_key]: sampleAnswerForKind(firstField.field_kind) }, null, 2));
    }
  }

  function newFormDraft() {
    setSelectedFormId("");
    setFormName("Support intake");
    setFormEnabled(false);
    setFieldKey("issue");
    setFieldLabel("What do you need help with?");
    setFieldKind("paragraph");
    setFieldRequired(true);
    setFieldPosition("0");
    setFormAnswers("{\n  \"issue\": \"I need help with setup.\"\n}");
  }

  const saveCategory = useMutation({
    mutationFn: () => {
      const body = {
        guild_id: overview.guildId,
        name: categoryName.trim(),
        config: categoryConfig(),
        enabled: categoryEnabled,
        ...actorPayload(),
      };
      if (activeCategory) {
        return requestTicketsApi<TicketCategoryRecord>(`tickets/categories/${encodeURIComponent(activeCategory.id)}`, {
          method: "PATCH",
          headers: { "content-type": "application/json" },
          body: JSON.stringify(body),
        });
      }
      return requestTicketsApi<TicketCategoryRecord>("tickets/categories", {
        method: "POST",
        headers: { "content-type": "application/json" },
        body: JSON.stringify(body),
      });
    },
    onSuccess: async (result) => {
      report(activeCategory ? "Category saved" : "Category created", result, (category) => {
        if (category?.id) {
          selectCategory(category);
        }
        return category ? `${category.name} is ${category.enabled ? "enabled" : "in test mode"}.` : "Rust saved the category.";
      });
      if (result.ok) {
        await refreshTickets();
      }
    },
  });

  const toggleCategory = useMutation({
    mutationFn: ({ category, enabled }: { category: TicketCategoryRecord; enabled: boolean }) =>
      requestTicketsApi<TicketCategoryRecord>(`tickets/categories/${encodeURIComponent(category.id)}`, {
        method: "PATCH",
        headers: { "content-type": "application/json" },
        body: JSON.stringify({
          enabled,
          ...actorPayload(),
        }),
      }),
    onSuccess: async (result) => {
      report("Category status updated", result, (category) => {
        if (category?.id && category.id === selectedCategoryId) {
          setCategoryEnabled(category.enabled);
        }
        return category ? `${category.name} is ${category.enabled ? "enabled" : "paused"}.` : "Rust updated the category.";
      });
      if (result.ok) {
        await refreshTickets();
      }
    },
  });

  const openTicket = useMutation({
    mutationFn: (category: TicketCategoryRecord) =>
      requestTicketsApi<TicketOpenPayload>(`tickets/categories/${encodeURIComponent(category.id)}/open`, {
        method: "POST",
        headers: { "content-type": "application/json" },
        body: JSON.stringify({
          opener_user_id: openerUserId.trim(),
          channel_id: effectiveChannelId,
          subject: ticketSubject.trim() || undefined,
          summary: ticketSummary.trim() || undefined,
          ...actorPayload(),
        }),
      }),
    onSuccess: async (result) => {
      report("Ticket preview opened", result, (payload) => {
        if (payload?.preview?.content) {
          setServerPreview(payload.preview.content);
        }
        return payload?.delivery_id ? `Rust recorded ticket test mode delivery ${payload.delivery_id}.` : "Rust opened the ticket test mode.";
      });
      if (result.ok) {
        await refreshTickets();
      }
    },
  });

  const saveForm = useMutation({
    mutationFn: () => {
      const body = {
        guild_id: overview.guildId,
        name: formName.trim(),
        enabled: formEnabled,
        ...actorPayload(),
      };
      if (activeForm) {
        return requestTicketsApi<FormRecord>(`forms/${encodeURIComponent(activeForm.form.id)}`, {
          method: "PATCH",
          headers: { "content-type": "application/json" },
          body: JSON.stringify(body),
        });
      }
      return requestTicketsApi<FormRecord>("forms", {
        method: "POST",
        headers: { "content-type": "application/json" },
        body: JSON.stringify(body),
      });
    },
    onSuccess: async (result) => {
      report(activeForm ? "Form saved" : "Form created", result, (form) => {
        if (form?.id) {
          setSelectedFormId(form.id);
          setFormName(form.name);
          setFormEnabled(form.enabled);
        }
        return form ? `${form.name} is ${form.enabled ? "enabled" : "in test mode"}.` : "Rust saved the form.";
      });
      if (result.ok) {
        await refreshTickets();
      }
    },
  });

  const toggleForm = useMutation({
    mutationFn: ({ form, enabled }: { form: FormRecord; enabled: boolean }) =>
      requestTicketsApi<FormRecord>(`forms/${encodeURIComponent(form.id)}`, {
        method: "PATCH",
        headers: { "content-type": "application/json" },
        body: JSON.stringify({
          enabled,
          ...actorPayload(),
        }),
      }),
    onSuccess: async (result) => {
      report("Form status updated", result, (form) => {
        if (form?.id && form.id === selectedFormId) {
          setFormEnabled(form.enabled);
        }
        return form ? `${form.name} is ${form.enabled ? "enabled" : "paused"}.` : "Rust updated the form.";
      });
      if (result.ok) {
        await refreshTickets();
      }
    },
  });

  const addField = useMutation({
    mutationFn: (formId: string) =>
      requestTicketsApi<FormFieldRecord>(`forms/${encodeURIComponent(formId)}/fields`, {
        method: "POST",
        headers: { "content-type": "application/json" },
        body: JSON.stringify({
          field_key: normalizeFieldKey(fieldKey),
          label: fieldLabel.trim(),
          field_kind: fieldKind,
          required: fieldRequired,
          position: Number.parseInt(fieldPosition, 10) || 0,
          ...actorPayload(),
        }),
      }),
    onSuccess: async (result) => {
      report("Form field added", result, (field) => {
        if (field?.field_key) {
          setFormAnswers(JSON.stringify({ [field.field_key]: sampleAnswerForKind(field.field_kind) }, null, 2));
        }
        return field ? `${field.label} is stored as ${field.field_kind}.` : "Rust added the form field.";
      });
      if (result.ok) {
        await refreshTickets();
      }
    },
  });

  const submitForm = useMutation({
    mutationFn: (formId: string) =>
      requestTicketsApi<FormSubmitPayload>(`forms/${encodeURIComponent(formId)}/submit`, {
        method: "POST",
        headers: { "content-type": "application/json" },
        body: JSON.stringify({
          submitter_user_id: openerUserId.trim() || undefined,
          answers: parseAnswers(formAnswers),
          ...actorPayload(),
        }),
      }),
    onSuccess: async (result) => {
      report("Form submission recorded", result, (payload) =>
        payload?.submission?.id ? `Rust recorded form submission ${payload.submission.id}.` : "Rust recorded the form submission."
      );
      if (result.ok) {
        await refreshTickets();
      }
    },
  });

  const busy =
    data.isFetching ||
    saveCategory.isPending ||
    toggleCategory.isPending ||
    openTicket.isPending ||
    saveForm.isPending ||
    toggleForm.isPending ||
    addField.isPending ||
    submitForm.isPending;

  return (
    <div className={cn(styles.workbench, styles.ticketsWorkbench)} data-testid="tickets-workbench">
      <section className={styles.livePanel}>
        <div className={styles.panelHead}>
          <div>
            <p className="context-label">Tickets Studio</p>
            <h3>Support intake and forms</h3>
          </div>
          <StatusPill state={data.categoriesState}>{data.categoriesLabel}</StatusPill>
        </div>

        <div className={styles.statGrid}>
          <TicketStat label="Categories" value={String(data.categories.length)} state={data.categoriesState} />
          <TicketStat label="Tickets" value={String(data.tickets.length)} state={data.ticketsState} />
          <TicketStat label="Forms" value={String(data.forms.length)} state={data.formsState} />
        </div>

        <StudioWorkflowStrip
          label="Ticket workflow"
          steps={[
            { label: "Configure", detail: "Category and intake form", state: data.categoriesState },
            { label: "Preview", detail: "Discord owner view", state: "test-mode" },
            { label: "Test", detail: "Open a safe ticket", state: data.ticketsState },
            { label: "Proof", detail: "Transcript and delivery", state: data.formsState },
            { label: "Publish", detail: activeCategory?.enabled ? "Enabled" : "Explicit enable", state: activeCategory?.enabled ? "ready" : "needs-proof" },
          ]}
        />

        <FieldSet className={styles.sourceForm}>
          <FieldLegend>{activeCategory ? "Edit category" : "Create category"}</FieldLegend>
          <FieldGroup className={styles.formGrid}>
            <Field>
              <FieldLabel htmlFor="ticket-category-name">Category name</FieldLabel>
              <Input id="ticket-category-name" value={categoryName} maxLength={80} onChange={(event) => setCategoryName(event.target.value)} />
            </Field>
            <Field>
              <FieldLabel>Status</FieldLabel>
              <ToggleGroup
                type="single"
                variant="outline"
                value={categoryEnabled ? "enabled" : "paused"}
                onValueChange={(value) => {
                  if (value === "enabled" || value === "paused") {
                    setCategoryEnabled(value === "enabled");
                  }
                }}
              >
                <ToggleGroupItem value="paused">Test mode</ToggleGroupItem>
                <ToggleGroupItem value="enabled">Enabled</ToggleGroupItem>
              </ToggleGroup>
            </Field>
            <Field>
              <FieldLabel>Staff role</FieldLabel>
              <RoleSelect roles={data.roleOptions} value={effectiveStaffRoleId} onValueChange={setStaffRoleId} includeNone />
            </Field>
            <Field>
              <FieldLabel htmlFor="ticket-auto-close-hours">Auto-close hours</FieldLabel>
              <Input id="ticket-auto-close-hours" inputMode="numeric" value={autoCloseHours} onChange={(event) => setAutoCloseHours(event.target.value)} />
            </Field>
            <Field className={styles.fullSpan}>
              <FieldLabel>Feature switches</FieldLabel>
              <ToggleGroup
                type="multiple"
                variant="outline"
                value={[
                  transcriptsEnabled ? "transcripts" : "",
                  priorityEnabled ? "priority" : "",
                  anonymousAllowed ? "anonymous" : "",
                  autoCloseEnabled ? "auto_close" : "",
                ].filter(Boolean)}
                onValueChange={(values) => {
                  setTranscriptsEnabled(values.includes("transcripts"));
                  setPriorityEnabled(values.includes("priority"));
                  setAnonymousAllowed(values.includes("anonymous"));
                  setAutoCloseEnabled(values.includes("auto_close"));
                }}
              >
                <ToggleGroupItem value="transcripts">Transcripts</ToggleGroupItem>
                <ToggleGroupItem value="priority">Priority</ToggleGroupItem>
                <ToggleGroupItem value="anonymous">Anonymous</ToggleGroupItem>
                <ToggleGroupItem value="auto_close">Auto-close</ToggleGroupItem>
              </ToggleGroup>
            </Field>
            <Field className={styles.fullSpan}>
              <FieldLabel htmlFor="ticket-opening-prompt">Opening prompt</FieldLabel>
              <Textarea id="ticket-opening-prompt" value={openingPrompt} onChange={(event) => setOpeningPrompt(event.target.value)} />
            </Field>
          </FieldGroup>
          <div className={styles.buttonRow}>
            <Button type="button" disabled={!canWrite || busy || !categoryName.trim()} onClick={() => saveCategory.mutate()}>
              {activeCategory ? <SaveIcon data-icon="inline-start" /> : <PlusIcon data-icon="inline-start" />}
              {activeCategory ? "Save category" : "Create category"}
            </Button>
            <Button type="button" variant="outline" onClick={newCategoryDraft}>
              New category
            </Button>
            <Button type="button" disabled={!canWrite || busy || !activeCategory || !effectiveChannelId || !openerUserId.trim()} onClick={() => activeCategory && openTicket.mutate(activeCategory)}>
              <SendIcon data-icon="inline-start" />
              Open test mode
            </Button>
          </div>
        </FieldSet>

        {data.categories.length > 0 ? (
          <Table className={styles.sourceTable}>
            <TableHeader>
              <TableRow>
                <TableHead>Category</TableHead>
                <TableHead>Prompt</TableHead>
                <TableHead>Status</TableHead>
                <TableHead>Actions</TableHead>
              </TableRow>
            </TableHeader>
            <TableBody>
              {data.categories.map((category) => (
                <TableRow data-state={category.id === selectedCategoryId ? "selected" : undefined} key={category.id}>
                  <TableCell>
                    <button className={styles.textPickButton} type="button" onClick={() => selectCategory(category)}>
                      <strong>{category.name}</strong>
                      <small>{category.id}</small>
                    </button>
                  </TableCell>
                  <TableCell>{category.config?.opening_prompt ?? "No prompt"}</TableCell>
                  <TableCell>
                    <StatusPill state={category.enabled ? "ready" : "test-mode"}>{category.enabled ? "Enabled" : "Test mode"}</StatusPill>
                  </TableCell>
                  <TableCell>
                    <div className={styles.actionButtons}>
                      <Button type="button" size="sm" variant="outline" disabled={!canWrite || busy} onClick={() => toggleCategory.mutate({ category, enabled: !category.enabled })}>
                        {category.enabled ? <PowerOffIcon data-icon="inline-start" /> : <PowerIcon data-icon="inline-start" />}
                        {category.enabled ? "Pause" : "Enable"}
                      </Button>
                      <Button type="button" size="sm" disabled={!canWrite || busy || !effectiveChannelId || !openerUserId.trim()} onClick={() => openTicket.mutate(category)}>
                        <SendIcon data-icon="inline-start" />
                        Test
                      </Button>
                    </div>
                  </TableCell>
                </TableRow>
              ))}
            </TableBody>
          </Table>
        ) : (
          <Empty className={styles.emptyState}>
            <EmptyHeader>
              <EmptyMedia variant="icon">
                <TicketIcon />
              </EmptyMedia>
              <EmptyTitle>No ticket categories yet</EmptyTitle>
              <EmptyDescription>Create a support category before opening test mode ticket previews.</EmptyDescription>
            </EmptyHeader>
          </Empty>
        )}

        {notice ? (
          <Alert className={styles.resultAlert} variant={notice.state === "blocked" ? "destructive" : "default"}>
            {notice.state === "blocked" ? <AlertTriangleIcon /> : <CheckCircle2Icon />}
            <AlertTitle>{notice.title}</AlertTitle>
            <AlertDescription>{notice.detail}</AlertDescription>
          </Alert>
        ) : null}
      </section>

      <section className={styles.eventsDiscordCard}>
        <div className={styles.panelSubhead}>
          <span>
            <p className="context-label">Discord Preview</p>
            <h3>{previewTitle}</h3>
          </span>
          <StatusPill state={activeCategory?.enabled ? "ready" : "test-mode"}>
            {activeCategory?.enabled ? "Enabled" : "Test mode"}
          </StatusPill>
        </div>
        <DiscordTicketPreview title={previewTitle} content={previewContent} />
        <StudioLifecyclePreview label="Ticket lifecycle preview" steps={ticketLifecycleSteps(data.tickets[0]?.status)} />

        <FieldSet className={styles.sourceForm}>
          <FieldLegend>Open ticket proof</FieldLegend>
          <FieldGroup className={styles.formGrid}>
            <Field>
              <FieldLabel>Receipt channel</FieldLabel>
              <ChannelSelect channels={data.channelOptions} value={effectiveChannelId} onValueChange={setOpenChannelId} />
            </Field>
            <Field>
              <FieldLabel htmlFor="ticket-opener">Opener user id</FieldLabel>
              <Input id="ticket-opener" value={openerUserId} onChange={(event) => setOpenerUserId(event.target.value)} />
            </Field>
            <Field>
              <FieldLabel htmlFor="ticket-subject">Subject</FieldLabel>
              <Input id="ticket-subject" value={ticketSubject} maxLength={160} onChange={(event) => {
                setTicketSubject(event.target.value);
                setServerPreview("");
              }} />
            </Field>
            <Field className={styles.fullSpan}>
              <FieldLabel htmlFor="ticket-summary">Summary</FieldLabel>
              <Textarea id="ticket-summary" value={ticketSummary} onChange={(event) => setTicketSummary(event.target.value)} />
            </Field>
          </FieldGroup>
        </FieldSet>

        <FieldSet className={styles.sourceForm}>
          <FieldLegend>{activeForm ? "Edit form" : "Create form"}</FieldLegend>
          <FieldGroup className={styles.formGrid}>
            <Field>
              <FieldLabel htmlFor="ticket-form-name">Form name</FieldLabel>
              <Input id="ticket-form-name" value={formName} maxLength={80} onChange={(event) => setFormName(event.target.value)} />
            </Field>
            <Field>
              <FieldLabel>Status</FieldLabel>
              <ToggleGroup
                type="single"
                variant="outline"
                value={formEnabled ? "enabled" : "paused"}
                onValueChange={(value) => {
                  if (value === "enabled" || value === "paused") {
                    setFormEnabled(value === "enabled");
                  }
                }}
              >
                <ToggleGroupItem value="paused">Test mode</ToggleGroupItem>
                <ToggleGroupItem value="enabled">Enabled</ToggleGroupItem>
              </ToggleGroup>
            </Field>
          </FieldGroup>
          <div className={styles.buttonRow}>
            <Button type="button" disabled={!canWrite || busy || !formName.trim()} onClick={() => saveForm.mutate()}>
              {activeForm ? <SaveIcon data-icon="inline-start" /> : <PlusIcon data-icon="inline-start" />}
              {activeForm ? "Save form" : "Create form"}
            </Button>
            <Button type="button" variant="outline" onClick={newFormDraft}>
              New form
            </Button>
          </div>
        </FieldSet>

        <FieldSet className={styles.sourceForm}>
          <FieldLegend>Form fields and submission</FieldLegend>
          <FieldGroup className={styles.formGrid}>
            <Field>
              <FieldLabel htmlFor="ticket-field-key">Field key</FieldLabel>
              <Input id="ticket-field-key" value={fieldKey} onChange={(event) => setFieldKey(normalizeFieldKey(event.target.value))} />
            </Field>
            <Field>
              <FieldLabel>Field kind</FieldLabel>
              <FieldKindSelect value={fieldKind} onValueChange={setFieldKind} />
            </Field>
            <Field>
              <FieldLabel htmlFor="ticket-field-label">Label</FieldLabel>
              <Input id="ticket-field-label" value={fieldLabel} onChange={(event) => setFieldLabel(event.target.value)} />
            </Field>
            <Field>
              <FieldLabel htmlFor="ticket-field-position">Position</FieldLabel>
              <Input id="ticket-field-position" inputMode="numeric" value={fieldPosition} onChange={(event) => setFieldPosition(event.target.value)} />
            </Field>
            <Field>
              <FieldLabel>Required</FieldLabel>
              <ToggleGroup
                type="single"
                variant="outline"
                value={fieldRequired ? "required" : "optional"}
                onValueChange={(value) => {
                  if (value === "required" || value === "optional") {
                    setFieldRequired(value === "required");
                  }
                }}
              >
                <ToggleGroupItem value="required">Required</ToggleGroupItem>
                <ToggleGroupItem value="optional">Optional</ToggleGroupItem>
              </ToggleGroup>
            </Field>
            <Field className={styles.fullSpan}>
              <Accordion type="single" collapsible className={styles.advancedAccordion}>
                <AccordionItem value="ticket-form-answers">
                  <AccordionTrigger>Advanced test answers JSON</AccordionTrigger>
                  <AccordionContent>
                    <FieldDescription>
                      Used only when recording a form submission proof. Normal ticket setup does not require editing this.
                    </FieldDescription>
                    <Textarea
                      id="ticket-form-answers"
                      className={styles.payloadEditor}
                      value={formAnswers}
                      onChange={(event) => setFormAnswers(event.target.value)}
                    />
                  </AccordionContent>
                </AccordionItem>
              </Accordion>
            </Field>
          </FieldGroup>
          <div className={styles.buttonRow}>
            <Button type="button" disabled={!canWrite || busy || !activeForm || !fieldKey.trim() || !fieldLabel.trim()} onClick={() => activeForm && addField.mutate(activeForm.form.id)}>
              <PlusIcon data-icon="inline-start" />
              Add field
            </Button>
            <Button type="button" disabled={!canWrite || busy || !activeForm || activeForm.fields.length === 0} onClick={() => activeForm && submitForm.mutate(activeForm.form.id)}>
              <SendIcon data-icon="inline-start" />
              Submit proof
            </Button>
          </div>
        </FieldSet>

        {data.forms.length > 0 ? (
          <Table className={styles.sourceTable}>
            <TableHeader>
              <TableRow>
                <TableHead>Form</TableHead>
                <TableHead>Fields</TableHead>
                <TableHead>Status</TableHead>
                <TableHead>Actions</TableHead>
              </TableRow>
            </TableHeader>
            <TableBody>
              {data.forms.map((view) => (
                <TableRow data-state={view.form.id === selectedFormId ? "selected" : undefined} key={view.form.id}>
                  <TableCell>
                    <button className={styles.textPickButton} type="button" onClick={() => selectForm(view)}>
                      <strong>{view.form.name}</strong>
                      <small>{view.form.id}</small>
                    </button>
                  </TableCell>
                  <TableCell>{view.fields.length}</TableCell>
                  <TableCell>
                    <StatusPill state={view.form.enabled ? "ready" : "test-mode"}>{view.form.enabled ? "Enabled" : "Test mode"}</StatusPill>
                  </TableCell>
                  <TableCell>
                    <Button type="button" size="sm" variant="outline" disabled={!canWrite || busy} onClick={() => toggleForm.mutate({ form: view.form, enabled: !view.form.enabled })}>
                      {view.form.enabled ? <PowerOffIcon data-icon="inline-start" /> : <PowerIcon data-icon="inline-start" />}
                      {view.form.enabled ? "Pause" : "Enable"}
                    </Button>
                  </TableCell>
                </TableRow>
              ))}
            </TableBody>
          </Table>
        ) : (
          <Empty className={styles.emptyState}>
            <EmptyHeader>
              <EmptyMedia variant="icon">
                <FileTextIcon />
              </EmptyMedia>
              <EmptyTitle>No forms yet</EmptyTitle>
              <EmptyDescription>Create an intake form and add fields before recording a submission proof.</EmptyDescription>
            </EmptyHeader>
          </Empty>
        )}
      </section>
    </div>
  );
}

export function TicketsPreview({
  overview,
  session,
}: {
  overview: AdminOverview;
  session: AdminSession;
}) {
  const data = useTicketsData(overview.guildId);
  const firstCategory = data.categories[0] ?? null;
  const preview = buildLocalTicketPreview(
    firstCategory?.name ?? "Support",
    session.user_id ?? "123456789012345678",
    "Need help",
    firstCategory?.config?.opening_prompt ?? defaultPrompt
  );

  return (
    <div className={cn(styles.previewPanel, styles.ticketsPreviewPanel)}>
      <section className={styles.discordPreviewCard}>
        <div className={styles.panelSubhead}>
          <span>
            <p className="context-label">Tickets Preview</p>
            <h3>{firstCategory?.name ?? "Support intake"}</h3>
          </span>
          <StatusPill state={firstCategory?.enabled ? "ready" : "test-mode"}>
            {firstCategory?.enabled ? "Enabled" : "Test mode"}
          </StatusPill>
        </div>
        <DiscordTicketPreview title="New ticket: Need help" content={preview} />
      </section>

      <section className={styles.livePanel}>
        <div className={styles.panelHead}>
          <div>
            <p className="context-label">Ticket Registry</p>
            <h3>{data.categories.length} category record(s)</h3>
          </div>
          <StatusPill state={session.authenticated ? data.categoriesState : "needs-proof"}>
            {session.authenticated ? data.categoriesLabel : "Login needed"}
          </StatusPill>
        </div>
        <div className={styles.itemList}>
          {data.categories.slice(0, 4).map((category) => (
            <article className={styles.itemCard} key={category.id}>
              <div>
                <strong>{category.name}</strong>
                <StatusPill state={category.enabled ? "ready" : "test-mode"}>{category.enabled ? "Enabled" : "Test mode"}</StatusPill>
              </div>
              <small>{category.config?.opening_prompt ?? "No prompt configured"}</small>
            </article>
          ))}
          {data.categories.length === 0 ? (
            <div className={styles.emptyCard}>Create a ticket category from the Studio tab.</div>
          ) : null}
        </div>
      </section>
    </div>
  );
}

export function TicketsProof({
  overview,
  session,
}: {
  overview: AdminOverview;
  session: AdminSession;
}) {
  const data = useTicketsData(overview.guildId);
  const latestTicket = data.tickets[0];
  const latestDelivery = data.deliveries[0];
  const rows = [
    {
      label: "Admin session",
      detail: session.authenticated ? `${session.username ?? "Discord user"} can manage tickets.` : "Discord login is required.",
      state: session.authenticated ? "ready" : "needs-proof",
    },
    {
      label: "Ticket categories",
      detail: data.categoriesDetail,
      state: data.categoriesState,
    },
    {
      label: "Forms",
      detail: data.formsDetail,
      state: data.formsState,
    },
    {
      label: "Latest proof",
      detail: latestTicket?.id
        ? `${recordStatusLabel(latestTicket.status)} ticket ${shortId(latestTicket.id)} opened by ${shortId(latestTicket.opener_user_id)}.`
        : latestDelivery?.id
          ? `${recordStatusLabel(latestDelivery.status)} ticket delivery ${shortId(latestDelivery.id)}.`
          : "Open a ticket or submit a form to create proof.",
      state: latestTicket || latestDelivery ? "ready" : "watch",
    },
  ] as const;

  return (
    <div className={cn(styles.proofPanel, styles.proofGrid)}>
      {rows.map((row) => (
        <article className={styles.proofCard} key={row.label}>
          <StatusIcon state={row.state} />
          <div>
            <strong>{row.label}</strong>
            <p>{row.detail}</p>
          </div>
          <StatusPill state={row.state}>{proofLabel(row.state)}</StatusPill>
        </article>
      ))}
    </div>
  );
}

function TicketStat({ label, value, state }: { label: string; value: string; state: ReadinessState }) {
  return (
    <span className={styles.statCell}>
      <small>{label}</small>
      <b>{value}</b>
      <StatusPill state={state}>{proofLabel(state)}</StatusPill>
    </span>
  );
}

function ticketLifecycleSteps(latestStatus?: string) {
  const normalized = latestStatus?.toLowerCase() ?? "";
  return [
    { label: "Opened", detail: latestStatus ? recordStatusLabel(latestStatus) : "Test mode", state: latestStatus ? "ready" : "test-mode" },
    { label: "Assigned", detail: "Staff owner", state: normalized.includes("assigned") ? "ready" : "watch" },
    { label: "In progress", detail: "Support work", state: normalized.includes("progress") ? "ready" : "watch" },
    { label: "Closed", detail: "Resolved", state: normalized.includes("closed") ? "ready" : "needs-proof" },
    { label: "Transcript saved", detail: "Proof receipt", state: normalized.includes("closed") ? "ready" : "needs-proof" },
  ] satisfies Array<{ label: string; detail: string; state: ReadinessState }>;
}

function DiscordTicketPreview({ title, content }: { title: string; content: string }) {
  return (
    <div className={styles.discordLivePreview}>
      <div className={styles.previewChrome}>
        <span>#support</span>
        <StatusPill state="test-mode">Preview</StatusPill>
      </div>
      <div className={styles.discordMessagePreview}>
        <span className={styles.discordAvatar}>T</span>
        <div>
          <strong>TJARVIS Support</strong>
          <small>{title}</small>
          <p>{content}</p>
        </div>
      </div>
    </div>
  );
}

function ChannelSelect({
  channels,
  value,
  onValueChange,
}: {
  channels: DiscordChannelRecord[];
  value: string;
  onValueChange: (value: string) => void;
}) {
  return (
    <Select value={value} onValueChange={onValueChange} disabled={channels.length === 0}>
      <SelectTrigger className={styles.selectTrigger}>
        <SelectValue placeholder={channels.length > 0 ? "Select channel" : "No synced channels"} />
      </SelectTrigger>
      <SelectContent>
        <SelectGroup>
          {channels.map((channel) => (
            <SelectItem value={channel.channel_id} key={channel.channel_id}>
              {channelLabel(channel)}
            </SelectItem>
          ))}
        </SelectGroup>
      </SelectContent>
    </Select>
  );
}

function RoleSelect({
  roles,
  value,
  onValueChange,
  includeNone,
}: {
  roles: DiscordRoleRecord[];
  value: string;
  onValueChange: (value: string) => void;
  includeNone?: boolean;
}) {
  const effectiveValue = value || (includeNone ? "none" : roles[0]?.role_id ?? "");
  return (
    <Select
      value={effectiveValue}
      onValueChange={(nextValue) => onValueChange(nextValue === "none" ? "" : nextValue)}
      disabled={roles.length === 0 && !includeNone}
    >
      <SelectTrigger className={styles.selectTrigger}>
        <SelectValue placeholder={roles.length > 0 ? "Select role" : "No synced roles"} />
      </SelectTrigger>
      <SelectContent>
        <SelectGroup>
          {includeNone ? <SelectItem value="none">No staff role</SelectItem> : null}
          {roles.map((role) => (
            <SelectItem value={role.role_id} key={role.role_id}>
              {roleLabel(role)}
            </SelectItem>
          ))}
        </SelectGroup>
      </SelectContent>
    </Select>
  );
}

function FieldKindSelect({ value, onValueChange }: { value: string; onValueChange: (value: string) => void }) {
  return (
    <Select value={value} onValueChange={onValueChange}>
      <SelectTrigger className={styles.selectTrigger}>
        <SelectValue placeholder="Field kind" />
      </SelectTrigger>
      <SelectContent>
        <SelectGroup>
          <SelectItem value="text">Text</SelectItem>
          <SelectItem value="paragraph">Paragraph</SelectItem>
          <SelectItem value="number">Number</SelectItem>
          <SelectItem value="boolean">Yes / no</SelectItem>
        </SelectGroup>
      </SelectContent>
    </Select>
  );
}

function useTicketsData(guildId: string) {
  const guild = encodeURIComponent(guildId);
  const categoriesQuery = useTicketsQuery<CategoriesPayload>(`tickets/categories?guild_id=${guild}`);
  const ticketsQuery = useTicketsQuery<TicketsPayload>(`tickets?guild_id=${guild}`);
  const formsQuery = useTicketsQuery<FormsPayload>(`forms?guild_id=${guild}`);
  const channelsQuery = useTicketsQuery<DiscordChannelsPayload>(`discord/guilds/${guild}/channels`);
  const rolesQuery = useTicketsQuery<DiscordRolesPayload>(`discord/guilds/${guild}/roles`);
  const deliveriesQuery = useTicketsQuery<WebhookDeliveriesPayload>(`webhook-deliveries?guild_id=${guild}&module_key=tickets&limit=10`);

  const categories = useMemo(
    () => (categoriesQuery.data?.ok ? categoriesQuery.data.payload?.categories ?? [] : []),
    [categoriesQuery.data]
  );
  const tickets = useMemo(
    () => (ticketsQuery.data?.ok ? ticketsQuery.data.payload?.tickets ?? [] : []),
    [ticketsQuery.data]
  );
  const forms = useMemo(
    () => (formsQuery.data?.ok ? formsQuery.data.payload?.forms ?? [] : []),
    [formsQuery.data]
  );
  const channels = useMemo(
    () => (channelsQuery.data?.ok ? channelsQuery.data.payload?.channels ?? [] : []),
    [channelsQuery.data]
  );
  const roles = useMemo(
    () => (rolesQuery.data?.ok ? rolesQuery.data.payload?.roles ?? [] : []),
    [rolesQuery.data]
  );
  const deliveries = useMemo(
    () => (deliveriesQuery.data?.ok ? deliveriesQuery.data.payload?.deliveries ?? [] : []),
    [deliveriesQuery.data]
  );
  const channelOptions = useMemo(
    () =>
      channels
        .filter((channel) => channel.bot_can_view && channel.bot_can_send_messages)
        .sort((left, right) => channelLabel(left).localeCompare(channelLabel(right))),
    [channels]
  );
  const roleOptions = useMemo(
    () =>
      roles
        .filter((role) => !role.is_deleted && role.name !== "@everyone")
        .sort((left, right) => (right.position ?? 0) - (left.position ?? 0)),
    [roles]
  );

  return {
    categories,
    tickets,
    forms,
    channels,
    roles,
    deliveries,
    channelOptions,
    roleOptions,
    isFetching:
      categoriesQuery.isFetching ||
      ticketsQuery.isFetching ||
      formsQuery.isFetching ||
      channelsQuery.isFetching ||
      rolesQuery.isFetching ||
      deliveriesQuery.isFetching,
    categoriesState: stateFromResult(categoriesQuery.data, categoriesQuery.isFetching),
    ticketsState: stateFromResult(ticketsQuery.data, ticketsQuery.isFetching),
    formsState: stateFromResult(formsQuery.data, formsQuery.isFetching),
    deliveriesState: stateFromResult(deliveriesQuery.data, deliveriesQuery.isFetching),
    categoriesLabel: labelFromResult(categoriesQuery.data, categoriesQuery.isFetching),
    categoriesDetail: categoriesQuery.data?.ok
      ? `${categories.length} ticket category record(s) loaded from Rust.`
      : protectedDetail(categoriesQuery.data, "Ticket categories have not loaded."),
    formsDetail: formsQuery.data?.ok
      ? `${forms.length} form record(s) loaded from Rust.`
      : protectedDetail(formsQuery.data, "Forms have not loaded."),
  };
}

function useTicketsQuery<T>(path: string) {
  return useQuery({
    queryKey: ["tickets-workbench", path],
    queryFn: () => fetchTicketsApi<T>(path),
    staleTime: 20_000,
    retry: false,
  });
}

async function fetchTicketsApi<T>(path: string): Promise<ApiResult<T>> {
  return requestTicketsApi<T>(path, { method: "GET" });
}

async function requestTicketsApi<T>(path: string, init: RequestInit): Promise<ApiResult<T>> {
  const response = await fetch(`/api/tjarvis/${path}`, {
    ...init,
    cache: "no-store",
  });
  const text = await response.text();
  let payload: T | null = null;

  if (text) {
    try {
      payload = JSON.parse(text) as T;
    } catch {
      payload = null;
    }
  }

  return {
    ok: response.ok,
    status: response.status,
    payload,
    error: payload && typeof payload === "object" && "error" in payload
      ? String((payload as { error?: unknown }).error)
      : undefined,
  };
}

function stateFromResult(result: ApiResult<unknown> | undefined, isFetching: boolean): ReadinessState {
  if (isFetching && !result) {
    return "test-mode";
  }
  if (!result) {
    return "watch";
  }
  if (result.ok) {
    return "ready";
  }
  if (result.status === 401 || result.status === 403) {
    return "needs-proof";
  }
  return "blocked";
}

function labelFromResult(result: ApiResult<unknown> | undefined, isFetching: boolean) {
  if (isFetching && !result) {
    return "Loading";
  }
  if (!result) {
    return "Waiting";
  }
  if (result.ok) {
    return "Rust data";
  }
  if (result.status === 401 || result.status === 403) {
    return "Session needed";
  }
  return `HTTP ${result.status}`;
}

function protectedDetail(result: ApiResult<unknown> | undefined, fallback: string) {
  if (!result) {
    return fallback;
  }
  if (result.status === 401 || result.status === 403) {
    return "Discord owner session is required.";
  }
  return result.error ?? `Rust returned HTTP ${result.status}.`;
}

function proofLabel(state: ReadinessState) {
  if (state === "ready") {
    return "Ready";
  }
  if (state === "blocked") {
    return "Blocked";
  }
  if (state === "needs-proof") {
    return "Login";
  }
  if (state === "test-mode") {
    return "Test mode";
  }
  return "Watch";
}

function buildLocalTicketPreview(categoryName: string, userId: string, subject: string, summary: string) {
  const safeUserId = userId.trim() || "123456789012345678";
  const safeSubject = subject.trim();
  const lead = safeSubject
    ? `<@${safeUserId}> opened a ticket: ${safeSubject}`
    : `<@${safeUserId}> opened a ${categoryName.trim() || "Support"} ticket.`;
  return summary.trim() ? `${lead}\n\n${summary.trim()}` : lead;
}

function parseAnswers(value: string) {
  const parsed = JSON.parse(value);
  if (!parsed || Array.isArray(parsed) || typeof parsed !== "object") {
    throw new Error("Form answers must be a JSON object.");
  }
  return parsed as Record<string, unknown>;
}

function sampleAnswerForKind(kind: string) {
  if (kind === "number") {
    return 1;
  }
  if (kind === "boolean") {
    return true;
  }
  return "I need help with setup.";
}

function normalizeFieldKey(value: string) {
  return value
    .toLowerCase()
    .replace(/[^a-z0-9_-]/g, "")
    .slice(0, 48);
}

function preferredTicketChannelId(channels: DiscordChannelRecord[]) {
  return (
    channels.find((channel) => channel.name?.toLowerCase().includes("support"))?.channel_id ??
    channels.find((channel) => channel.name?.toLowerCase().includes("ticket"))?.channel_id ??
    channels.find((channel) => channel.name?.toLowerCase().includes("general"))?.channel_id ??
    channels[0]?.channel_id ??
    ""
  );
}

function safeChannelId(value: string, channels: DiscordChannelRecord[], fallback: string) {
  if (channels.some((channel) => channel.channel_id === value)) {
    return value;
  }
  return fallback;
}

function safeRoleId(value: string, roles: DiscordRoleRecord[], fallback: string) {
  if (!value) {
    return "";
  }
  if (roles.some((role) => role.role_id === value)) {
    return value;
  }
  return fallback;
}

function channelLabel(channel: DiscordChannelRecord) {
  const name = channel.name?.trim() || channel.channel_id;
  return `#${name}${channel.bot_can_manage_webhooks ? "" : " - no webhooks"}`;
}

function roleLabel(role: DiscordRoleRecord) {
  return role.name?.trim() || role.role_id;
}

function shortId(value: string) {
  return value.length > 12 ? `${value.slice(0, 8)}...${value.slice(-4)}` : value;
}
