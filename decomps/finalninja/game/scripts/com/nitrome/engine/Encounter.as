package com.nitrome.engine
{
   import com.nitrome.engine_specific.Player;
   import com.nitrome.engine_specific.Star;
   import flash.display.Sprite;
   
   public class Encounter extends Clip
   {
      
      public var active:Boolean;
      
      public var has_collision:Boolean;
      
      public var kill_on_collision:Boolean;
      
      public var has_main:Boolean;
      
      public var spawned:Boolean = false;
      
      public var free:Boolean;
      
      public var reward:HiddenInt;
      
      public var x:Number;
      
      public var y:Number;
      
      public var skip:Boolean;
      
      public function Encounter(param1:Sprite, param2:Game, param3:Boolean)
      {
         super(param1,param2);
         this.free = param3;
         encounter = true;
         this.x = param1.x;
         this.y = param1.y;
         this.active = true;
         this.has_main = false;
         this.has_collision = true;
         this.kill_on_collision = false;
         this.skip = false;
         param2.addEncounter(this);
      }
      
      override public function remove() : void
      {
         var _loc1_:int = 0;
         var _loc2_:int = 0;
         if(this.active)
         {
            this.active = false;
            if(!this.free)
            {
               g.scroller.map_array_layers[layer][init_y][init_x] = tile_id;
            }
            else
            {
               _loc1_ = this.x * g.SCALE >> 0;
               _loc2_ = this.y * g.SCALE >> 0;
               if(g.scroller.map_array_layers[layer][_loc2_][_loc1_] == 0 || g.scroller.map_array_layers[layer][_loc2_][_loc1_] == null)
               {
                  g.scroller.map_array_layers[layer][_loc2_][_loc1_] = tile_id;
               }
               else
               {
                  g.scroller.map_array_layers[layer][init_y][init_x] = tile_id;
               }
            }
         }
      }
      
      public function resolvePlayerCollision(param1:Player) : void
      {
      }
      
      public function standdown() : void
      {
      }
      
      public function alert() : void
      {
      }
      
      public function contains(param1:Number, param2:Number) : Boolean
      {
         return false;
      }
      
      public function debug() : void
      {
      }
      
      public function resolveWeaponCollision(param1:Star) : void
      {
      }
      
      public function intersects(param1:Rect) : Boolean
      {
         return false;
      }
      
      public function unpause() : void
      {
      }
   }
}

