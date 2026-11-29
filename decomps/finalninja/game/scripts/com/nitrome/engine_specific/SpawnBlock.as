package com.nitrome.engine_specific
{
   import com.nitrome.engine.Clip;
   import com.nitrome.engine.Encounter;
   import com.nitrome.engine.Scroller;
   import flash.display.MovieClip;
   import flash.display.Sprite;
   
   public class SpawnBlock extends EncounterBlock
   {
      
      public static const SPAWN_TOTAL:int = 6;
      
      public static const INACTIVE:int = 1;
      
      public static const ACTIVE:int = 2;
      
      public var spawn_num:int;
      
      public var state:int;
      
      public var backing:Sprite;
      
      public var child:Clip;
      
      public var spawn_id:int;
      
      public function SpawnBlock(param1:Sprite, param2:Game)
      {
         super(param1,param2);
         spawn = true;
         this.state = param2.alert_state;
         this.spawn_num = SPAWN_TOTAL;
         if(this.state == ACTIVE)
         {
            (param1 as MovieClip).gotoAndStop("active");
            has_main = true;
         }
         else if(this.state == INACTIVE)
         {
            (param1 as MovieClip).gotoAndStop("inactive");
         }
      }
      
      override public function alert() : void
      {
         (mc as MovieClip).gotoAndPlay("activating");
         has_main = true;
         this.spawn_num = SPAWN_TOTAL;
      }
      
      override public function standdown() : void
      {
         (mc as MovieClip).gotoAndPlay("deactivating");
         has_main = false;
         this.child = null;
      }
      
      override public function remove() : void
      {
         if(active)
         {
            active = false;
            g.scroller.map_array_layers[layer][map_y][map_x] = tile_id;
            if(this.backing.parent != null)
            {
               this.backing.parent.removeChild(this.backing);
            }
         }
      }
      
      public function main() : void
      {
         if(this.spawn_num > 0 && (this.child == null || this.child != null && !(this.child as Encounter).active))
         {
            g.scroller.changeLayer(Scroller.ENCOUNTER_LAYER);
            g.scroller.map_array[map_y][map_x] = this.spawn_id;
            g.scroller.tile_maker.mapElement(map_x,map_y);
            this.child = g.encounters[g.encounters.length - 1];
            (this.child as Encounter).spawned = true;
            --this.spawn_num;
         }
      }
   }
}

