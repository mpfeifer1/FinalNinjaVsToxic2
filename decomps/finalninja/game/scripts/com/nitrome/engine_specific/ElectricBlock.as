package com.nitrome.engine_specific
{
   import com.nitrome.engine.Rect;
   import flash.display.Sprite;
   
   public class ElectricBlock extends EncounterBlock
   {
      
      internal var collision_rect:Rect;
      
      public function ElectricBlock(param1:Sprite, param2:Game)
      {
         super(param1,param2);
         this.collision_rect = new Rect(x - 5,y - 5,param2.scale + 10,param2.scale + 10);
         has_collision = true;
      }
      
      override public function intersects(param1:Rect) : Boolean
      {
         return this.collision_rect.intersects(param1);
      }
      
      override public function resolvePlayerCollision(param1:Player) : void
      {
         param1.hit();
      }
   }
}

