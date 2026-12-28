CREATE TABLE _meta (key TEXT PRIMARY KEY, value TEXT NOT NULL) WITHOUT ROWID;
CREATE TABLE _dict (id INTEGER PRIMARY KEY, tbl TEXT NOT NULL, col TEXT NOT NULL, version INTEGER NOT NULL, sha256 TEXT NOT NULL, bytes BLOB NOT NULL, UNIQUE (tbl, col, version));
CREATE TABLE "author" (
  "id" INTEGER PRIMARY KEY,
  "name" TEXT,
  "short_name" TEXT,
  "death_year" INTEGER,
  "biography" BLOB
);
CREATE TABLE "book" (
  "id" INTEGER PRIMARY KEY,
  "title" TEXT,
  "kind" INTEGER,
  "summary" BLOB,
  "author_id" INTEGER,
  "compiler_id" INTEGER,
  "strength" INTEGER,
  "fame" INTEGER,
  "sort_order" INTEGER,
  "takhreej_book" TEXT,
  "takhreej_author" TEXT,
  "takhreej_author_death_year" INTEGER,
  "default_hadith_id" INTEGER,
  "card_info" BLOB,
  "print1_edition" TEXT,
  "print2_edition" TEXT,
  "part_page_edition" TEXT,
  "tree_base" INTEGER,
  "narrators_count" INTEGER,
  "first_paragraph_prev_id" INTEGER,
  "last_paragraph_next_id" INTEGER
);
CREATE INDEX "ix_book_author_id" ON "book" ("author_id");
CREATE INDEX "ix_book_kind_sort_order" ON "book" ("kind", "sort_order");
CREATE TABLE "missing_hadith" (
  "hadith_id" INTEGER PRIMARY KEY,
  "book_id" INTEGER,
  FOREIGN KEY ("book_id") REFERENCES "book"("id")
);
CREATE TABLE "category" (
  "id" INTEGER PRIMARY KEY,
  "name" TEXT,
  "parent_id" INTEGER,
  "sibling_ord" INTEGER
);
CREATE INDEX "ix_category_parent_id" ON "category" ("parent_id");
CREATE TABLE "book_category" (
  "id" INTEGER PRIMARY KEY,
  "book_id" INTEGER,
  "category_id" INTEGER,
  FOREIGN KEY ("book_id") REFERENCES "book"("id"),
  FOREIGN KEY ("category_id") REFERENCES "category"("id")
);
CREATE INDEX "ix_book_category_book_id" ON "book_category" ("book_id");
CREATE INDEX "ix_book_category_category_id" ON "book_category" ("category_id");
CREATE TABLE "book_extra_narrator" (
  "book_id" INTEGER,
  "narrator_id" INTEGER,
  "narrator_name" TEXT,
  "hadiths_count" INTEGER,
  PRIMARY KEY ("book_id", "narrator_id")
) WITHOUT ROWID;
CREATE INDEX "ix_book_extra_narrator_narrator_id" ON "book_extra_narrator" ("narrator_id");
CREATE TABLE "node" (
  "id" INTEGER PRIMARY KEY,
  "book_id" INTEGER,
  "parent_id" INTEGER,
  "sibling_ord" INTEGER,
  "is_leaf" INTEGER,
  "is_paragraph" INTEGER,
  "content" BLOB,
  "tarf" BLOB,
  "part_num" INTEGER,
  "page_num" INTEGER,
  "services_mask" INTEGER,
  FOREIGN KEY ("book_id") REFERENCES "book"("id")
);
CREATE INDEX "ix_node_book_id_parent_id" ON "node" ("book_id", "parent_id");
CREATE INDEX "ix_node_parent_id" ON "node" ("parent_id");
CREATE INDEX "ix_node_book_id_part_num_page_num" ON "node" ("book_id", "part_num", "page_num");
CREATE TABLE "node_heading_override" (
  "node_id" INTEGER PRIMARY KEY,
  "section_text" TEXT,
  "chapter_text" TEXT,
  FOREIGN KEY ("node_id") REFERENCES "node"("id")
);
CREATE TABLE "hadith" (
  "node_id" INTEGER PRIMARY KEY,
  "numbering_original" TEXT,
  "numbering_print1" TEXT,
  "numbering_print2" TEXT,
  "compiler_id" INTEGER,
  FOREIGN KEY ("node_id") REFERENCES "node"("id")
);
CREATE INDEX "ix_hadith_numbering_original" ON "hadith" ("numbering_original");
CREATE TABLE "hadith_takhreej_book" (
  "node_id" INTEGER,
  "pos" INTEGER,
  "book_id" INTEGER,
  PRIMARY KEY ("node_id", "pos"),
  FOREIGN KEY ("node_id") REFERENCES "node"("id"),
  FOREIGN KEY ("book_id") REFERENCES "book"("id")
) WITHOUT ROWID;
CREATE INDEX "ix_hadith_takhreej_book_book_id_node_id" ON "hadith_takhreej_book" ("book_id", "node_id");
CREATE TABLE "node_page" (
  "node_id" INTEGER,
  "page_seq" INTEGER,
  "part_num" INTEGER,
  "page_num" INTEGER,
  "next_page_seq" INTEGER,
  "prev_page_seq" INTEGER,
  FOREIGN KEY ("node_id") REFERENCES "node"("id")
);
CREATE INDEX "ix_node_page_node_id_page_seq" ON "node_page" ("node_id", "page_seq");
CREATE TABLE "service_kind" (
  "bit" INTEGER PRIMARY KEY,
  "code" TEXT,
  "original_column" TEXT
);
CREATE TABLE "service_type" (
  "id" INTEGER PRIMARY KEY,
  "name" TEXT
);
CREATE TABLE "hadith_service" (
  "hadith_id" INTEGER,
  "seq" INTEGER,
  "service_node_id" INTEGER,
  "type_id" INTEGER,
  "reserve" INTEGER,
  PRIMARY KEY ("hadith_id", "seq")
) WITHOUT ROWID;
CREATE INDEX "ix_hadith_service_service_node_id" ON "hadith_service" ("service_node_id");
CREATE TABLE "compound_matn" (
  "id" INTEGER PRIMARY KEY,
  "matn" BLOB,
  "hadith_id" INTEGER,
  "isnad_summary" BLOB
);
CREATE INDEX "ix_compound_matn_hadith_id" ON "compound_matn" ("hadith_id");
CREATE TABLE "matn_group_member" (
  "hadith_id" INTEGER,
  "seq" INTEGER,
  "group_id" INTEGER,
  PRIMARY KEY ("hadith_id", "seq")
) WITHOUT ROWID;
CREATE INDEX "ix_matn_group_member_group_id" ON "matn_group_member" ("group_id");
CREATE TABLE "takhreej" (
  "hadith_id" INTEGER,
  "seq" INTEGER,
  "group_id" INTEGER,
  "compound_matn_id" INTEGER,
  "pivot_name" TEXT,
  "pivot_id" INTEGER,
  "chain_narrators" TEXT,
  "matn_length" INTEGER,
  "is_story" INTEGER,
  PRIMARY KEY ("hadith_id", "seq")
) WITHOUT ROWID;
CREATE INDEX "ix_takhreej_pivot_id" ON "takhreej" ("pivot_id");
CREATE INDEX "ix_takhreej_group_id" ON "takhreej" ("group_id");
CREATE TABLE "matn_comparison" (
  "master_id" INTEGER PRIMARY KEY,
  "pairs" BLOB
);
CREATE TABLE "matn_comparison_note" (
  "id" INTEGER PRIMARY KEY,
  "text" TEXT
);
CREATE TABLE "markup_link" (
  "tag" TEXT,
  "in_list" INTEGER,
  "link" INTEGER,
  "nodes" BLOB,
  PRIMARY KEY ("tag", "in_list", "link")
) WITHOUT ROWID;
CREATE TABLE "hadith_number" (
  "kind" INTEGER,
  "token" TEXT,
  "nodes" BLOB,
  PRIMARY KEY ("kind", "token")
) WITHOUT ROWID;
CREATE TABLE "isnad" (
  "id" INTEGER PRIMARY KEY,
  "hadiths_count" INTEGER
);
CREATE TABLE "isnad_narrator" (
  "isnad_id" INTEGER,
  "pos" INTEGER,
  "narrator_id" INTEGER,
  PRIMARY KEY ("isnad_id", "pos")
) WITHOUT ROWID;
CREATE INDEX "ix_isnad_narrator_narrator_id" ON "isnad_narrator" ("narrator_id");
CREATE TABLE "isnad_type_item" (
  "isnad_id" INTEGER,
  "pos" INTEGER,
  "type_id" INTEGER,
  PRIMARY KEY ("isnad_id", "pos")
) WITHOUT ROWID;
CREATE TABLE "isnad_type" (
  "id" INTEGER PRIMARY KEY,
  "name" TEXT
);
CREATE TABLE "tahdith_chain" (
  "id" INTEGER PRIMARY KEY
);
CREATE TABLE "tahdith_chain_item" (
  "chain_id" INTEGER,
  "pos" INTEGER,
  "narrator_id" INTEGER,
  "form_id" INTEGER,
  PRIMARY KEY ("chain_id", "pos")
) WITHOUT ROWID;
CREATE INDEX "ix_tahdith_chain_item_narrator_id" ON "tahdith_chain_item" ("narrator_id");
CREATE TABLE "tahdith_form" (
  "id" INTEGER PRIMARY KEY,
  "name" TEXT
);
CREATE TABLE "hadith_isnad" (
  "hadith_id" INTEGER,
  "isnad_id" INTEGER,
  "isnad_kind" INTEGER,
  "tahdith_chain_id" INTEGER,
  PRIMARY KEY ("hadith_id", "isnad_id", "isnad_kind", "tahdith_chain_id")
);
CREATE INDEX "ix_hadith_isnad_isnad_id" ON "hadith_isnad" ("isnad_id");
CREATE INDEX "ix_hadith_isnad_tahdith_chain_id" ON "hadith_isnad" ("tahdith_chain_id");
CREATE TABLE "isnad_relation_type" (
  "id" INTEGER PRIMARY KEY,
  "name" TEXT
);
CREATE TABLE "isnad_relation" (
  "id" INTEGER PRIMARY KEY,
  "hadith_id" INTEGER,
  "isnad_id" INTEGER,
  "relation_type_id" INTEGER
);
CREATE INDEX "ix_isnad_relation_hadith_id" ON "isnad_relation" ("hadith_id");
CREATE INDEX "ix_isnad_relation_isnad_id" ON "isnad_relation" ("isnad_id");
CREATE TABLE "isnad_relation_narrator" (
  "relation_id" INTEGER,
  "pos" INTEGER,
  "narrator_id" INTEGER,
  PRIMARY KEY ("relation_id", "pos")
) WITHOUT ROWID;
CREATE INDEX "ix_isnad_relation_narrator_narrator_id" ON "isnad_relation_narrator" ("narrator_id");
CREATE TABLE "chain_tree" (
  "id" INTEGER PRIMARY KEY,
  "name" TEXT,
  "parent_id" INTEGER,
  "sibling_ord" INTEGER,
  "narrator_id" INTEGER,
  "is_marfu" INTEGER,
  "is_mawquf" INTEGER,
  "is_maqtu" INTEGER,
  "is_marfu_hukm" INTEGER
);
CREATE INDEX "ix_chain_tree_parent_id" ON "chain_tree" ("parent_id");
CREATE INDEX "ix_chain_tree_narrator_id" ON "chain_tree" ("narrator_id");
CREATE TABLE "narrator" (
  "id" INTEGER PRIMARY KEY,
  "name" TEXT,
  "short_name" TEXT,
  "fame_name" TEXT,
  "kunya" TEXT,
  "laqab" TEXT,
  "nasab" TEXT,
  "tabaqa" TEXT,
  "tabaqa_num" INTEGER,
  "birth_year" TEXT,
  "death_year" TEXT,
  "death_year_num" INTEGER,
  "birth_city" TEXT,
  "death_city" TEXT,
  "living_city" TEXT,
  "kinship" TEXT,
  "madhhab" TEXT,
  "journey_city" TEXT,
  "journey_date" TEXT,
  "rank_ibn_hajar" TEXT,
  "rank_dhahabi" TEXT,
  "hadiths_count" INTEGER,
  "notes" BLOB,
  "is_narrator" INTEGER,
  "is_scholar" INTEGER,
  "is_noun" INTEGER,
  "is_for_work" INTEGER,
  "is_ambiguous" INTEGER,
  "has_narrations" INTEGER
);
CREATE INDEX "ix_narrator_is_narrator_has_narrations_name" ON "narrator" ("is_narrator", "has_narrations", "name");
CREATE INDEX "ix_narrator_death_year_num" ON "narrator" ("death_year_num");
CREATE TABLE "narrator_book" (
  "narrator_id" INTEGER,
  "book_id" INTEGER,
  PRIMARY KEY ("narrator_id", "book_id")
) WITHOUT ROWID;
CREATE INDEX "ix_narrator_book_book_id_narrator_id" ON "narrator_book" ("book_id", "narrator_id");
CREATE TABLE "narrator_name_form" (
  "id" INTEGER PRIMARY KEY,
  "narrator_id" INTEGER,
  "text" TEXT,
  "text_shape" TEXT,
  "frequency" INTEGER,
  "form_text_id" INTEGER
);
CREATE INDEX "ix_narrator_name_form_narrator_id" ON "narrator_name_form" ("narrator_id");
CREATE TABLE "narrator_teacher" (
  "student_id" INTEGER,
  "teacher_id" INTEGER,
  "hadiths_count" INTEGER,
  PRIMARY KEY ("student_id", "teacher_id")
);
CREATE INDEX "ix_narrator_teacher_teacher_id_student_id" ON "narrator_teacher" ("teacher_id", "student_id");
CREATE TABLE "critic" (
  "id" INTEGER PRIMARY KEY,
  "scholar_id" INTEGER,
  "relater_id" INTEGER,
  "scholar_name" TEXT,
  "relater_name" TEXT
);
CREATE INDEX "ix_critic_scholar_id" ON "critic" ("scholar_id");
CREATE INDEX "ix_critic_relater_id" ON "critic" ("relater_id");
CREATE TABLE "critic_say" (
  "id" INTEGER PRIMARY KEY,
  "narrator_id" INTEGER,
  "text" BLOB,
  "sort" INTEGER
);
CREATE INDEX "ix_critic_say_narrator_id_sort" ON "critic_say" ("narrator_id", "sort");
CREATE TABLE "critic_say_critic" (
  "say_id" INTEGER,
  "critic_id" INTEGER,
  "seq" INTEGER,
  FOREIGN KEY ("say_id") REFERENCES "critic_say"("id")
);
CREATE INDEX "ix_critic_say_critic_say_id" ON "critic_say_critic" ("say_id");
CREATE INDEX "ix_critic_say_critic_critic_id" ON "critic_say_critic" ("critic_id");
CREATE TABLE "critic_say_source" (
  "say_id" INTEGER,
  "service_node_id" INTEGER,
  "link_id" INTEGER,
  "is_hadith_node" INTEGER,
  PRIMARY KEY ("say_id", "service_node_id", "link_id"),
  FOREIGN KEY ("say_id") REFERENCES "critic_say"("id")
);
CREATE INDEX "ix_critic_say_source_service_node_id" ON "critic_say_source" ("service_node_id");
CREATE TABLE "jarh_term" (
  "id" INTEGER PRIMARY KEY,
  "text" TEXT,
  "sort" INTEGER,
  "is_taqrib" INTEGER
);
CREATE TABLE "narrator_jarh" (
  "narrator_id" INTEGER,
  "term_id" INTEGER,
  "say_id" INTEGER,
  FOREIGN KEY ("say_id") REFERENCES "critic_say"("id")
);
CREATE INDEX "ix_narrator_jarh_narrator_id" ON "narrator_jarh" ("narrator_id");
CREATE INDEX "ix_narrator_jarh_term_id" ON "narrator_jarh" ("term_id");
CREATE INDEX "ix_narrator_jarh_say_id" ON "narrator_jarh" ("say_id");
CREATE TABLE "narrator_relation_type" (
  "id" INTEGER PRIMARY KEY,
  "text" TEXT,
  "parent_id" INTEGER,
  "sibling_ord" INTEGER,
  "node_id" INTEGER
);
CREATE INDEX "ix_narrator_relation_type_parent_id" ON "narrator_relation_type" ("parent_id");
CREATE TABLE "narrator_relation" (
  "first_id" INTEGER,
  "second_id" INTEGER,
  "say_id" INTEGER,
  "type_id" INTEGER,
  "is_teacher" INTEGER,
  "reserve" TEXT,
  "seq" INTEGER
);
CREATE INDEX "ix_narrator_relation_first_id" ON "narrator_relation" ("first_id");
CREATE INDEX "ix_narrator_relation_second_id" ON "narrator_relation" ("second_id");
CREATE INDEX "ix_narrator_relation_say_id" ON "narrator_relation" ("say_id");
CREATE TABLE "narrator_biography_source" (
  "narrator_id" INTEGER,
  "service_node_id" INTEGER,
  PRIMARY KEY ("narrator_id", "service_node_id")
) WITHOUT ROWID;
CREATE INDEX "ix_narrator_biography_source_service_node_id" ON "narrator_biography_source" ("service_node_id");
CREATE TABLE "mudabbaj_pair" (
  "id" INTEGER,
  "teacher_id" INTEGER,
  "teacher_name" TEXT,
  "narrator_id" INTEGER,
  "narrator_name" TEXT,
  PRIMARY KEY ("id", "teacher_id", "narrator_id")
);
CREATE INDEX "ix_mudabbaj_pair_narrator_id" ON "mudabbaj_pair" ("narrator_id");
CREATE TABLE "judgment_scholar" (
  "id" INTEGER PRIMARY KEY,
  "name" TEXT
);
CREATE TABLE "judgment" (
  "id" INTEGER PRIMARY KEY,
  "scholar_id" INTEGER,
  "text" BLOB,
  "link_id" INTEGER,
  FOREIGN KEY ("scholar_id") REFERENCES "judgment_scholar"("id")
);
CREATE INDEX "ix_judgment_scholar_id" ON "judgment" ("scholar_id");
CREATE TABLE "judgment_source" (
  "judgment_id" INTEGER,
  "service_node_id" INTEGER,
  "is_hadith_node" INTEGER,
  PRIMARY KEY ("judgment_id", "service_node_id")
) WITHOUT ROWID;
CREATE INDEX "ix_judgment_source_service_node_id" ON "judgment_source" ("service_node_id");
CREATE TABLE "judgment_hadith" (
  "judgment_id" INTEGER,
  "hadith_id" INTEGER
);
CREATE INDEX "ix_judgment_hadith_judgment_id" ON "judgment_hadith" ("judgment_id");
CREATE INDEX "ix_judgment_hadith_hadith_id" ON "judgment_hadith" ("hadith_id");
CREATE TABLE "expression_topic" (
  "id" INTEGER PRIMARY KEY,
  "text" BLOB,
  "parent_id" INTEGER,
  "sibling_ord" INTEGER,
  "node_id" INTEGER,
  "is_matn" INTEGER,
  "is_isnad" INTEGER,
  "is_narrator" INTEGER,
  "is_colored" INTEGER
);
CREATE INDEX "ix_expression_topic_parent_id" ON "expression_topic" ("parent_id");
CREATE TABLE "expression_saying" (
  "topic_node_id" INTEGER,
  "scholar_id" INTEGER,
  "text" BLOB,
  "service_node_id" INTEGER,
  "link_id" INTEGER,
  PRIMARY KEY ("topic_node_id", "scholar_id", "service_node_id", "link_id")
);
CREATE INDEX "ix_expression_saying_service_node_id" ON "expression_saying" ("service_node_id");
CREATE TABLE "expression_hit" (
  "topic_node_id" INTEGER,
  "hit_id" INTEGER
);
CREATE INDEX "ix_expression_hit_topic_node_id" ON "expression_hit" ("topic_node_id");
CREATE TABLE "controversy_topic" (
  "id" INTEGER PRIMARY KEY,
  "text" BLOB,
  "parent_id" INTEGER,
  "sibling_ord" INTEGER,
  "node_id" INTEGER,
  "is_colored" INTEGER
);
CREATE INDEX "ix_controversy_topic_parent_id" ON "controversy_topic" ("parent_id");
CREATE INDEX "ix_controversy_topic_node_id" ON "controversy_topic" ("node_id");
CREATE TABLE "controversy_service" (
  "topic_node_id" INTEGER,
  "service_node_id" INTEGER,
  PRIMARY KEY ("topic_node_id", "service_node_id")
) WITHOUT ROWID;
CREATE INDEX "ix_controversy_service_service_node_id" ON "controversy_service" ("service_node_id");
CREATE TABLE "subject" (
  "id" INTEGER PRIMARY KEY,
  "title" TEXT,
  "parent_id" INTEGER,
  "sibling_ord" INTEGER,
  "node_id" INTEGER,
  "is_colored" INTEGER
);
CREATE INDEX "ix_subject_parent_id" ON "subject" ("parent_id");
CREATE INDEX "ix_subject_node_id" ON "subject" ("node_id");
CREATE TABLE "subject_hit" (
  "id" INTEGER PRIMARY KEY,
  "subject_id" INTEGER,
  "node_id" INTEGER
);
CREATE INDEX "ix_subject_hit_subject_id_node_id" ON "subject_hit" ("subject_id", "node_id");
CREATE INDEX "ix_subject_hit_node_id" ON "subject_hit" ("node_id");
CREATE TABLE "lexicon_item" (
  "lexicon_id" INTEGER,
  "id" INTEGER,
  "text" TEXT,
  "parent_id" INTEGER,
  "sibling_ord" INTEGER,
  "link_id" INTEGER,
  "results_count" INTEGER,
  "left_value" INTEGER,
  "right_value" INTEGER,
  PRIMARY KEY ("lexicon_id", "id")
) WITHOUT ROWID;
CREATE INDEX "ix_lexicon_item_lexicon_id_parent_id" ON "lexicon_item" ("lexicon_id", "parent_id");
CREATE TABLE "lexicon_description" (
  "lexicon_id" TEXT,
  "item_id" INTEGER,
  "service_node_id" INTEGER,
  PRIMARY KEY ("lexicon_id", "item_id", "service_node_id")
) WITHOUT ROWID;
CREATE INDEX "ix_lexicon_description_service_node_id" ON "lexicon_description" ("service_node_id");
CREATE TABLE "lexicon" (
  "id" INTEGER PRIMARY KEY,
  "name" TEXT
);
CREATE TABLE "group_list" (
  "id" INTEGER PRIMARY KEY,
  "name" TEXT
);
CREATE TABLE "group_list_item" (
  "list_id" INTEGER,
  "id" INTEGER,
  "text" TEXT,
  PRIMARY KEY ("list_id", "id")
) WITHOUT ROWID;
CREATE TABLE "proverb" (
  "id" INTEGER PRIMARY KEY,
  "text" BLOB
);
CREATE TABLE "matn_date" (
  "id" INTEGER PRIMARY KEY,
  "text" TEXT
);
CREATE TABLE "surah" (
  "id" INTEGER PRIMARY KEY,
  "name" TEXT,
  "has_tafsir" INTEGER,
  "has_qiraat" INTEGER
);
CREATE TABLE "ayah" (
  "id" INTEGER PRIMARY KEY,
  "surah_id" INTEGER,
  "ayah_num" INTEGER,
  "text" TEXT,
  "has_tafsir" INTEGER,
  "has_qiraat" INTEGER,
  "qiraat_text" TEXT,
  FOREIGN KEY ("surah_id") REFERENCES "surah"("id")
);
CREATE INDEX "ix_ayah_surah_id_ayah_num" ON "ayah" ("surah_id", "ayah_num");
CREATE TABLE "ayah_service" (
  "ayah_id" INTEGER,
  "service_node_id" INTEGER,
  "surah_id" INTEGER,
  "ayah_num" INTEGER,
  PRIMARY KEY ("ayah_id", "service_node_id")
) WITHOUT ROWID;
CREATE INDEX "ix_ayah_service_service_node_id" ON "ayah_service" ("service_node_id");
CREATE TABLE "ayah_qiraat_service" (
  "ayah_id" INTEGER,
  "service_node_id" INTEGER,
  PRIMARY KEY ("ayah_id", "service_node_id")
) WITHOUT ROWID;
CREATE INDEX "ix_ayah_qiraat_service_service_node_id" ON "ayah_qiraat_service" ("service_node_id");
CREATE TABLE "qiraat_reader" (
  "id" INTEGER PRIMARY KEY,
  "name" TEXT,
  "parent_id" INTEGER,
  "sibling_ord" INTEGER,
  "node_id" INTEGER,
  "is_colored" INTEGER
);
CREATE INDEX "ix_qiraat_reader_parent_id" ON "qiraat_reader" ("parent_id");
CREATE TABLE "qiraat_reader_ayah" (
  "reader_id" INTEGER,
  "ayah_id" INTEGER,
  PRIMARY KEY ("reader_id", "ayah_id")
) WITHOUT ROWID;
CREATE INDEX "ix_qiraat_reader_ayah_ayah_id" ON "qiraat_reader_ayah" ("ayah_id");
CREATE TABLE "index_kind" (
  "id" INTEGER PRIMARY KEY,
  "title" TEXT,
  "parent_id" INTEGER,
  "sibling_ord" INTEGER,
  "tag" TEXT,
  "attribute" TEXT,
  "value" TEXT
);
CREATE INDEX "ix_index_kind_parent_id" ON "index_kind" ("parent_id");
CREATE TABLE "index_item" (
  "id" INTEGER,
  "title" TEXT,
  "index_id" INTEGER
);
CREATE INDEX "ix_index_item_index_id_title" ON "index_item" ("index_id", "title");
CREATE INDEX "ix_index_item_id" ON "index_item" ("id");
