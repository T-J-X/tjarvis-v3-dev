create index if not exists idx_message_links_translation_root
    on message_links(guild_id, module_key, relation, original_channel_id, original_message_id);

create index if not exists idx_message_links_translation_linked
    on message_links(guild_id, module_key, relation, linked_channel_id, linked_message_id);
