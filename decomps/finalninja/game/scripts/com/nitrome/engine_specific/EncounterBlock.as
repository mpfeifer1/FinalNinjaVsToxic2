package com.nitrome.engine_specific
{
   import com.nitrome.engine.Encounter;
   import com.nitrome.engine.Rect;
   import flash.display.Sprite;
   
   public class EncounterBlock extends Encounter
   {
      
      public var b:Block;
      
      public var spawn:Boolean = false;
      
      public function EncounterBlock(param1:Sprite, param2:Game)
      {
         super(param1,param2,false);
         block = true;
         free = false;
         has_collision = false;
      }
      
      override public function debug() : void
      {
         this.b.draw(g.debug);
         if(this.b.stacked > 0)
         {
            if(this.b.stacked & Rect.UP)
            {
               g.debug.moveTo(this.b.x + this.b.width * 0.5,this.b.y + this.b.height * 0.5);
               g.debug.lineTo(this.b.x + this.b.width * 0.5,this.b.y);
            }
            if(this.b.stacked & Rect.RIGHT)
            {
               g.debug.moveTo(this.b.x + this.b.width * 0.5,this.b.y + this.b.height * 0.5);
               g.debug.lineTo(this.b.x + this.b.width,this.b.y + this.b.height * 0.5);
            }
            if(this.b.stacked & Rect.DOWN)
            {
               g.debug.moveTo(this.b.x + this.b.width * 0.5,this.b.y + this.b.height * 0.5);
               g.debug.lineTo(this.b.x + this.b.width * 0.5,this.b.y + this.b.height);
            }
            if(this.b.stacked & Rect.LEFT)
            {
               g.debug.moveTo(this.b.x + this.b.width * 0.5,this.b.y + this.b.height * 0.5);
               g.debug.lineTo(this.b.x,this.b.y + this.b.height * 0.5);
            }
         }
      }
   }
}

