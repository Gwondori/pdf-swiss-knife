// Grid whose cards can be reordered by dragging. Pointer based, so it keeps working while
// Tauri handles OS file drops (which disables HTML5 drag and drop inside the webview on Windows).
import { ReactNode } from "react";
import { SimpleGrid } from "@mantine/core";
import { closestCenter, DndContext, DragEndEvent, PointerSensor, useSensor, useSensors } from "@dnd-kit/core";
import { arrayMove, rectSortingStrategy, SortableContext, useSortable } from "@dnd-kit/sortable";
import { CSS } from "@dnd-kit/utilities";

// Movement needed before a press turns into a drag, so buttons on cards stay clickable.
const DRAG_ACTIVATION_DISTANCE = 6;
const GRID_COLUMNS = { base: 2, sm: 3, md: 4, lg: 5, xl: 6 };

interface SortableGridProps<T extends { id: string }> {
    items: T[];
    onReorder: (items: T[]) => void;
    renderItem: (item: T, index: number) => ReactNode;
}

function SortableCell({ id, children }: { id: string; children: ReactNode }) {
    const { attributes, listeners, setNodeRef, transform, transition, isDragging } = useSortable({ id });
    const style = {
        transform: CSS.Transform.toString(transform),
        transition,
        zIndex: isDragging ? 1 : undefined,
        opacity: isDragging ? 0.6 : 1,
        cursor: "grab",
        touchAction: "none",
    };
    return (
        <div ref={setNodeRef} style={style} {...attributes} {...listeners}>
            {children}
        </div>
    );
}

function SortableGrid<T extends { id: string }>({ items, onReorder, renderItem }: SortableGridProps<T>) {
    const sensors = useSensors(useSensor(PointerSensor, { activationConstraint: { distance: DRAG_ACTIVATION_DISTANCE } }));

    const handleDragEnd = (event: DragEndEvent) => {
        const { active, over } = event;
        if (!over || active.id === over.id) {
            return;
        }
        const from = items.findIndex((item) => item.id === active.id);
        const to = items.findIndex((item) => item.id === over.id);
        onReorder(arrayMove(items, from, to));
    };

    return (
        <DndContext sensors={sensors} collisionDetection={closestCenter} onDragEnd={handleDragEnd}>
            <SortableContext items={items.map((item) => item.id)} strategy={rectSortingStrategy}>
                <SimpleGrid cols={GRID_COLUMNS} spacing="md">
                    {items.map((item, index) => (
                        <SortableCell key={item.id} id={item.id}>
                            {renderItem(item, index)}
                        </SortableCell>
                    ))}
                </SimpleGrid>
            </SortableContext>
        </DndContext>
    );
}

export default SortableGrid;
